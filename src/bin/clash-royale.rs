//! `clash-royale` — a small, agent-friendly CLI for the official API.
//!
//! Build it with the optional `cli` feature:
//!
//! ```bash
//! cargo run --features cli --bin clash-royale -- catalog
//! ```

use std::io::IsTerminal;
use std::time::Duration;

use clap::{Args, Parser, Subcommand};
use serde::Serialize;
use serde_json::{json, Value};

use clash_royale_api::{
    catalog, ClanSearch, Client, Error, Page, Paging, Result, TournamentSearch,
};

const CATALOG_COLUMNS: &[&str] = &["command", "path", "returns", "summary"];
const CARD_COLUMNS: &[&str] = &["name", "id", "rarity", "elixirCost"];
const BATTLE_COLUMNS: &[&str] = &["battleTime", "type", "arena"];
const CHEST_COLUMNS: &[&str] = &["name", "index"];
const MEMBER_COLUMNS: &[&str] = &["name", "tag", "trophies", "role"];
const CLAN_SEARCH_COLUMNS: &[&str] = &["name", "tag", "clanScore", "members"];
const TOURNAMENT_SEARCH_COLUMNS: &[&str] = &["name", "tag", "status", "capacity"];
const LOCATION_COLUMNS: &[&str] = &["id", "name", "countryCode"];
const LEADERBOARD_COLUMNS: &[&str] = &["id", "name"];
const GLOBAL_TOURNAMENT_COLUMNS: &[&str] = &["tag", "title", "startTime", "endTime"];

#[derive(Debug, Parser)]
#[command(
    name = "clash-royale",
    version,
    about = "Query the official Clash Royale API from the terminal.",
    after_help = "Examples:\n  \
        clash-royale catalog --json\n  \
        clash-royale cards --json\n  \
        clash-royale player '#LPP289'\n  \
        clash-royale members '2PP' --all --jsonl\n  \
        clash-royale search-clans 'Royale' --json\n\n\
        Authentication:\n  \
        export CLASH_ROYALE_API_TOKEN='your-token'\n  \
        clash-royale doctor"
)]
struct Cli {
    /// Print pretty JSON (default when stdout is not a terminal).
    #[arg(long, global = true, conflicts_with_all = ["jsonl", "table"])]
    json: bool,

    /// Print one compact JSON object per line, ideal for streaming and jq.
    #[arg(long, global = true, conflicts_with_all = ["json", "table"])]
    jsonl: bool,

    /// Force a human-readable table.
    #[arg(long, global = true, conflicts_with_all = ["json", "jsonl"])]
    table: bool,

    /// Override the API base URL (HTTPS; HTTP only for loopback test servers).
    #[arg(long, global = true, value_name = "URL")]
    base_url: Option<String>,

    /// Request timeout in seconds.
    #[arg(long, global = true, default_value_t = 30, value_name = "SECONDS")]
    timeout: u64,

    /// How many times to retry throttled or failing requests.
    #[arg(long, global = true, default_value_t = 3, value_name = "N")]
    max_retries: u32,

    #[command(subcommand)]
    command: Command,
}

#[derive(Debug, Subcommand)]
enum Command {
    /// Print every supported operation with a ready-to-use example.
    Catalog,

    /// Fetch every card in the game.
    Cards,

    /// Fetch one player profile.
    Player {
        /// Player tag: 2PP, #2PP, %232PP and lowercase are all accepted.
        #[arg(value_name = "TAG")]
        tag: String,
    },

    /// Fetch a player's recent battles.
    Battles {
        /// Player tag.
        #[arg(value_name = "TAG")]
        tag: String,
    },

    /// Fetch a player's upcoming chests.
    Chests {
        /// Player tag.
        #[arg(value_name = "TAG")]
        tag: String,
    },

    /// Fetch one clan.
    Clan {
        /// Clan tag.
        #[arg(value_name = "TAG")]
        tag: String,
    },

    /// List a clan's members.
    Members {
        /// Clan tag.
        #[arg(value_name = "TAG")]
        tag: String,

        /// Fetch every remaining page.
        #[arg(long)]
        all: bool,

        #[command(flatten)]
        paging: PagingArgs,
    },

    /// Fetch a clan's current river race.
    RiverRace {
        /// Clan tag.
        #[arg(value_name = "TAG")]
        tag: String,
    },

    /// Search clans by name.
    SearchClans {
        /// Clan name fragment (at least three characters).
        #[arg(value_name = "NAME")]
        name: String,

        /// Filter by minimum clan score.
        #[arg(long)]
        min_score: Option<u32>,

        /// Filter by minimum member count.
        #[arg(long)]
        min_members: Option<u32>,

        /// Filter by maximum member count.
        #[arg(long)]
        max_members: Option<u32>,

        /// Filter by location id.
        #[arg(long)]
        location_id: Option<u64>,

        /// Fetch every remaining page.
        #[arg(long)]
        all: bool,

        #[command(flatten)]
        paging: PagingArgs,
    },

    /// Search tournaments by name.
    SearchTournaments {
        /// Tournament name fragment (at least three characters).
        #[arg(value_name = "NAME")]
        name: String,

        /// Fetch every remaining page.
        #[arg(long)]
        all: bool,

        #[command(flatten)]
        paging: PagingArgs,
    },

    /// List locations (countries and regions).
    Locations {
        /// Fetch every remaining page.
        #[arg(long)]
        all: bool,

        #[command(flatten)]
        paging: PagingArgs,
    },

    /// List trophy-road leaderboards.
    Leaderboards,

    /// List global tournaments anyone can join.
    GlobalTournaments,

    /// Call any endpoint directly, for operations not wrapped by the CLI.
    Raw {
        /// Path relative to the API root, e.g. /players/%232PP.
        #[arg(value_name = "PATH")]
        path: String,

        /// Query parameter as KEY=VALUE. Repeat for multiple parameters.
        #[arg(long = "query", value_name = "KEY=VALUE")]
        query: Vec<String>,
    },

    /// Check the token and IP allowlist with a real request.
    Doctor,
}

#[derive(Debug, Args)]
struct PagingArgs {
    /// Maximum number of items in this page.
    #[arg(long)]
    limit: Option<u32>,

    /// Cursor for the next page.
    #[arg(long)]
    after: Option<String>,

    /// Cursor for the previous page.
    #[arg(long)]
    before: Option<String>,
}

impl PagingArgs {
    fn paging(&self) -> Paging {
        Paging {
            limit: self.limit,
            after: self.after.clone(),
            before: self.before.clone(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Format {
    Json,
    Jsonl,
    Table,
}

impl Cli {
    fn format(&self) -> Format {
        if self.json {
            Format::Json
        } else if self.jsonl {
            Format::Jsonl
        } else if self.table || std::io::stdout().is_terminal() {
            Format::Table
        } else {
            Format::Json
        }
    }
}

struct Output {
    value: Value,
    items: Vec<Value>,
    columns: &'static [&'static str],
}

impl Output {
    fn from_value(value: Value, columns: &'static [&'static str]) -> Self {
        let items = match &value {
            Value::Array(items) => items.clone(),
            _ => vec![value.clone()],
        };
        Self {
            value,
            items,
            columns,
        }
    }

    fn many(value: Value, items: Vec<Value>, columns: &'static [&'static str]) -> Self {
        Self {
            value,
            items,
            columns,
        }
    }

    fn from_items<T: Serialize>(items: Vec<T>, columns: &'static [&'static str]) -> Result<Self> {
        let items = items
            .into_iter()
            .map(serde_json::to_value)
            .collect::<std::result::Result<Vec<_>, _>>()
            .map_err(serialize_error)?;
        Ok(Self::many(Value::Array(items.clone()), items, columns))
    }

    fn from_page<T: Serialize>(page: &Page<T>, columns: &'static [&'static str]) -> Result<Self> {
        let items = page
            .items
            .iter()
            .map(serde_json::to_value)
            .collect::<std::result::Result<Vec<_>, _>>()
            .map_err(serialize_error)?;
        Ok(Self::many(page.raw.clone(), items, columns))
    }

    fn cards(cards: clash_royale_api::CardList) -> Result<Self> {
        let value = serde_json::to_value(&cards).map_err(serialize_error)?;
        let mut items = value
            .get("items")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        if let Some(support_items) = value.get("supportItems").and_then(Value::as_array) {
            items.extend(support_items.iter().cloned());
        }
        Ok(Self::many(value, items, CARD_COLUMNS))
    }

    fn chests(chests: clash_royale_api::UpcomingChests) -> Result<Self> {
        let value = serde_json::to_value(&chests).map_err(serialize_error)?;
        let items = value
            .get("items")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        Ok(Self::many(value, items, CHEST_COLUMNS))
    }

    fn print(&self, format: Format) -> Result<()> {
        match format {
            Format::Json => println!(
                "{}",
                serde_json::to_string_pretty(&self.value).map_err(serialize_error)?
            ),
            Format::Jsonl => {
                for item in &self.items {
                    println!("{}", serde_json::to_string(item).map_err(serialize_error)?);
                }
            }
            Format::Table => print_table(self),
        }
        Ok(())
    }
}

fn serialize_error(source: serde_json::Error) -> Error {
    Error::Decode {
        endpoint: "CLI output".to_owned(),
        source,
    }
}

fn build_client(cli: &Cli) -> Result<Client> {
    let mut builder = Client::builder()
        .timeout(Duration::from_secs(cli.timeout))
        .max_retries(cli.max_retries);

    if let Some(base_url) = &cli.base_url {
        builder = builder.base_url(base_url.as_str());
    }

    builder.build()
}

async fn run(cli: &Cli) -> Result<Output> {
    if matches!(&cli.command, Command::Catalog) {
        return catalog_output();
    }

    let api = build_client(cli)?;

    match &cli.command {
        Command::Catalog => unreachable!("handled before building a client"),
        Command::Cards => Output::cards(api.cards().all().await?),
        Command::Player { tag } => {
            let player = api.players().get(tag.as_str()).await?;
            Ok(Output::from_value(
                serde_json::to_value(&player).map_err(serialize_error)?,
                &[],
            ))
        }
        Command::Battles { tag } => {
            let battles = api.players().battle_log(tag.as_str()).await?;
            Output::from_items(battles, BATTLE_COLUMNS)
        }
        Command::Chests { tag } => {
            let chests = api.players().upcoming_chests(tag.as_str()).await?;
            Output::chests(chests)
        }
        Command::Clan { tag } => {
            let clan = api.clans().get(tag.as_str()).await?;
            Ok(Output::from_value(
                serde_json::to_value(&clan).map_err(serialize_error)?,
                &[],
            ))
        }
        Command::Members { tag, all, paging } => {
            let page = api.clans().members(tag.as_str(), paging.paging()).await?;
            if *all {
                Output::from_items(page.all().await?, MEMBER_COLUMNS)
            } else {
                Output::from_page(&page, MEMBER_COLUMNS)
            }
        }
        Command::RiverRace { tag } => {
            let race = api.clans().current_river_race(tag.as_str()).await?;
            Ok(Output::from_value(
                serde_json::to_value(&race).map_err(serialize_error)?,
                &[],
            ))
        }
        Command::SearchClans {
            name,
            min_score,
            min_members,
            max_members,
            location_id,
            all,
            paging,
        } => {
            let mut search = ClanSearch::new().name(name.as_str());
            search.min_score = *min_score;
            search.min_members = *min_members;
            search.max_members = *max_members;
            search.location_id = *location_id;
            search.paging = paging.paging();

            let page = api.clans().search(search).await?;
            if *all {
                Output::from_items(page.all().await?, CLAN_SEARCH_COLUMNS)
            } else {
                Output::from_page(&page, CLAN_SEARCH_COLUMNS)
            }
        }
        Command::SearchTournaments { name, all, paging } => {
            let mut search = TournamentSearch::new().name(name.as_str());
            search.paging = paging.paging();

            let page = api.tournaments().search(search).await?;
            if *all {
                Output::from_items(page.all().await?, TOURNAMENT_SEARCH_COLUMNS)
            } else {
                Output::from_page(&page, TOURNAMENT_SEARCH_COLUMNS)
            }
        }
        Command::Locations { all, paging } => {
            let page = api.locations().list(paging.paging()).await?;
            if *all {
                Output::from_items(page.all().await?, LOCATION_COLUMNS)
            } else {
                Output::from_page(&page, LOCATION_COLUMNS)
            }
        }
        Command::Leaderboards => {
            Output::from_items(api.leaderboards().list().await?, LEADERBOARD_COLUMNS)
        }
        Command::GlobalTournaments => Output::from_items(
            api.global_tournaments().list().await?,
            GLOBAL_TOURNAMENT_COLUMNS,
        ),
        Command::Raw { path, query } => {
            let query = parse_query(query)?;
            let query_refs = query
                .iter()
                .map(|(key, value)| (key.as_str(), value.as_str()))
                .collect::<Vec<_>>();
            let value = api.raw().get_with(path, &query_refs).await?;
            Ok(Output::from_value(value, &[]))
        }
        Command::Doctor => {
            let cards = api.cards().all().await?;
            Ok(Output::from_value(
                json!({
                    "status": "ok",
                    "message": "token accepted and this IP is allowed",
                    "cards": cards.len_all(),
                }),
                &[],
            ))
        }
    }
}

fn catalog_output() -> Result<Output> {
    let items = catalog::endpoints()
        .iter()
        .map(|endpoint| {
            json!({
                "command": format!("{}.{}", endpoint.resource, endpoint.method),
                "path": endpoint.path,
                "returns": endpoint.returns,
                "paginated": endpoint.paginated,
                "summary": endpoint.summary,
                "usage": endpoint.usage,
            })
        })
        .collect::<Vec<_>>();

    Ok(Output::many(
        Value::Array(items.clone()),
        items,
        CATALOG_COLUMNS,
    ))
}

fn parse_query(raw: &[String]) -> Result<Vec<(String, String)>> {
    raw.iter()
        .map(|pair| {
            pair.split_once('=')
                .map(|(key, value)| (key.to_owned(), value.to_owned()))
                .ok_or_else(|| {
                    Error::Config(format!("invalid --query {pair:?}; expected KEY=VALUE"))
                })
        })
        .collect()
}

fn print_table(output: &Output) {
    if output.items.is_empty() {
        println!("(empty)");
        return;
    }

    if output.items.len() == 1 {
        if let Value::Object(object) = &output.items[0] {
            let mut shown = 0;
            for (key, value) in object {
                if value.is_null() {
                    continue;
                }
                if shown == 30 {
                    println!("...");
                    break;
                }
                println!("{key}: {}", cell(value));
                shown += 1;
            }
            return;
        }
        println!("{}", cell(&output.items[0]));
        return;
    }

    let columns: Vec<String> = if output.columns.is_empty() {
        output
            .items
            .iter()
            .find_map(Value::as_object)
            .map(|object| object.keys().take(8).cloned().collect())
            .unwrap_or_default()
    } else {
        output
            .columns
            .iter()
            .map(|column| (*column).to_owned())
            .collect()
    };

    if columns.is_empty() {
        for item in &output.items {
            println!("{}", cell(item));
        }
        return;
    }

    let rows = output
        .items
        .iter()
        .map(|item| {
            columns
                .iter()
                .map(|column| cell(item.get(column).unwrap_or(&Value::Null)))
                .collect::<Vec<_>>()
        })
        .collect::<Vec<_>>();

    let mut widths = columns.iter().map(String::len).collect::<Vec<_>>();
    for row in &rows {
        for (index, value) in row.iter().enumerate() {
            widths[index] = widths[index].max(value.chars().count());
        }
    }
    for width in &mut widths {
        *width = (*width).min(40);
    }

    print_row(&columns, &widths);
    println!(
        "{}",
        widths
            .iter()
            .map(|width| "-".repeat(*width))
            .collect::<Vec<_>>()
            .join("-+-")
    );
    for row in &rows {
        print_row(row, &widths);
    }
}

fn print_row(cells: &[String], widths: &[usize]) {
    let line = cells
        .iter()
        .enumerate()
        .map(|(index, value)| {
            let width = widths[index];
            format!("{:<width$}", truncate(value, width), width = width)
        })
        .collect::<Vec<_>>()
        .join(" | ");
    println!("{line}");
}

fn truncate(value: &str, width: usize) -> String {
    if value.chars().count() <= width {
        return value.to_owned();
    }
    if width <= 3 {
        return value.chars().take(width).collect();
    }
    let mut truncated = value.chars().take(width - 3).collect::<String>();
    truncated.push_str("...");
    truncated
}

fn cell(value: &Value) -> String {
    match value {
        Value::Null => "-".to_owned(),
        Value::String(string) => string.clone(),
        Value::Bool(boolean) => boolean.to_string(),
        Value::Number(number) => number.to_string(),
        Value::Array(_) => compact(value),
        Value::Object(object) => {
            if !object.is_empty() && object.values().all(Value::is_string) {
                object
                    .values()
                    .filter_map(Value::as_str)
                    .find(|value| !value.is_empty())
                    .unwrap_or_default()
                    .to_owned()
            } else {
                compact(value)
            }
        }
    }
}

fn compact(value: &Value) -> String {
    serde_json::to_string(value).unwrap_or_else(|_| "<unserializable>".to_owned())
}

fn print_error(error: &Error, format: Format) {
    match format {
        Format::Json | Format::Jsonl => {
            let payload = serde_json::to_string(&error_payload(error))
                .unwrap_or_else(|_| "{\"error\":{\"kind\":\"serialization\"}}".to_owned());
            eprintln!("{payload}");
        }
        Format::Table => eprintln!("error: {error}"),
    }
}

fn error_payload(error: &Error) -> Value {
    let (kind, status, reason, body) = match error {
        Error::Api(api) => (
            api.kind.as_str(),
            Some(api.status),
            api.reason.clone(),
            Some(api.body.clone()),
        ),
        Error::InvalidTag { .. } => ("invalid_tag", None, None, None),
        Error::MissingToken => ("missing_token", None, None, None),
        Error::Http(http) => (
            "http",
            http.status().map(|status| status.as_u16()),
            None,
            None,
        ),
        Error::Decode { .. } => ("decode", None, None, None),
        Error::Config(_) => ("config", None, None, None),
    };

    let mut object = serde_json::Map::new();
    object.insert("kind".to_owned(), json!(kind));
    object.insert("message".to_owned(), json!(error.to_string()));
    if let Some(status) = status {
        object.insert("status".to_owned(), json!(status));
    }
    if let Some(reason) = reason {
        object.insert("reason".to_owned(), json!(reason));
    }
    if let Some(body) = body {
        object.insert("body".to_owned(), body);
    }

    json!({ "error": object })
}

fn exit_code(error: &Error) -> u8 {
    match error {
        Error::InvalidTag { .. } | Error::MissingToken | Error::Config(_) => 2,
        Error::Api(_) => 3,
        Error::Http(_) | Error::Decode { .. } => 4,
    }
}

#[tokio::main]
async fn main() -> std::process::ExitCode {
    let cli = Cli::parse();
    let format = cli.format();

    match run(&cli).await {
        Ok(output) => match output.print(format) {
            Ok(()) => std::process::ExitCode::SUCCESS,
            Err(error) => {
                print_error(&error, format);
                std::process::ExitCode::from(4)
            }
        },
        Err(error) => {
            print_error(&error, format);
            std::process::ExitCode::from(exit_code(&error))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_query_pairs() {
        let query = parse_query(&["limit=10".to_owned(), "name=Royale".to_owned()]).unwrap();
        assert_eq!(
            query,
            vec![
                ("limit".to_owned(), "10".to_owned()),
                ("name".to_owned(), "Royale".to_owned())
            ]
        );
    }

    #[test]
    fn rejects_query_without_equals() {
        assert!(matches!(
            parse_query(&["limit".to_owned()]),
            Err(Error::Config(_))
        ));
    }

    #[test]
    fn maps_exit_codes() {
        assert_eq!(exit_code(&Error::MissingToken), 2);
        assert_eq!(
            exit_code(&Error::InvalidTag {
                tag: "x".to_owned(),
                hint: "hint",
            }),
            2
        );
        assert_eq!(exit_code(&Error::Config("bad".to_owned())), 2);
    }

    #[test]
    fn truncates_long_cells() {
        assert_eq!(truncate("abcdef", 5), "ab...");
        assert_eq!(truncate("abc", 5), "abc");
    }
}
