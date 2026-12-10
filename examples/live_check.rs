//! Live smoke test against the real Clash Royale API.
//!
//! This example exercises every operation in [`clash_royale_api::catalog`] and
//! reports whether the API returned data and whether the typed models decoded.
//! Tags and ids are discovered at runtime, so there is nothing to hardcode.
//!
//! ```bash
//! export CLASH_ROYALE_API_TOKEN="your-token"
//! cargo run --example live_check
//! cargo run --example live_check -- --json
//! ```
//!
//! If the token is bound to another IP, send the requests through the RoyaleAPI
//! proxy:
//!
//! ```bash
//! export CLASH_ROYALE_API_BASE_URL="https://proxy.royaleapi.dev/v1"
//! cargo run --example live_check
//! ```
//!
//! `--base-url URL` overrides the environment variable. The token is read from
//! the environment and never printed. Exit code is `0` when every reachable
//! check passed, `1` when something failed, and `2` when the client could not be
//! configured.

use std::future::Future;
use std::process::ExitCode;
use std::time::Instant;

use serde_json::{json, Value};

use clash_royale_api::{catalog, ClanSearch, Client, Error, Paging, Result, TournamentSearch};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Status {
    Ok,
    Expected,
    Skip,
    Fail,
}

impl Status {
    fn label(self) -> &'static str {
        match self {
            Self::Ok => "ok",
            Self::Expected => "expected",
            Self::Skip => "skip",
            Self::Fail => "FAIL",
        }
    }
}

struct Row {
    name: &'static str,
    status: Status,
    ms: Option<u128>,
    detail: String,
}

/// How to treat `404 Not Found` / `410 Gone`.
#[derive(Clone, Copy)]
enum Missing {
    /// A missing resource is a failure: the discovery data was valid.
    Fail,
    /// Missing data is legitimate for this endpoint.
    Ok(&'static str),
}

#[tokio::main]
async fn main() -> ExitCode {
    let mut json_output = false;
    let mut base_url = std::env::var("CLASH_ROYALE_API_BASE_URL")
        .ok()
        .filter(|url| !url.trim().is_empty());
    let mut arguments = std::env::args().skip(1);
    while let Some(argument) = arguments.next() {
        match argument.as_str() {
            "--json" => json_output = true,
            "--base-url" => base_url = arguments.next(),
            other => {
                if let Some(value) = other.strip_prefix("--base-url=") {
                    base_url = Some(value.to_owned());
                }
            }
        }
    }

    let mut builder = Client::builder();
    if let Some(url) = base_url.as_deref() {
        builder = builder.base_url(url);
    }
    let api = match builder.build() {
        Ok(api) => api,
        Err(error) => {
            eprintln!("live check cannot start: {error}");
            return ExitCode::from(2);
        }
    };

    let mut rows = Vec::new();

    // Reference data and discovery. These calls are also checks.
    let _cards = run(
        &mut rows,
        "cards.all",
        api.cards().all(),
        |cards| {
            let support = cards.support_items.as_ref().map_or(0, Vec::len);
            format!("{} cards ({support} support)", cards.len_all())
        },
        Missing::Fail,
    )
    .await;

    run(
        &mut rows,
        "events.list",
        api.events().list(),
        |events| format!("{} events", events.len()),
        Missing::Fail,
    )
    .await;

    let boards = run(
        &mut rows,
        "leaderboards.list",
        api.leaderboards().list(),
        |boards| format!("{} leaderboards", boards.len()),
        Missing::Fail,
    )
    .await;
    let leaderboard_id = boards
        .as_ref()
        .and_then(|boards| boards.iter().find_map(|board| board.id));
    // A league id is only valid for the leaderboard that returned it.
    let league_pair = boards.as_ref().and_then(|boards| {
        boards.iter().find_map(|board| {
            let board_id = board.id?;
            let league_id = board
                .leagues
                .as_ref()?
                .iter()
                .find_map(|league| league.get("id").and_then(json_u64))?;
            Some((board_id, league_id))
        })
    });

    let locations = run(
        &mut rows,
        "locations.list",
        api.locations().list(Paging::new().limit(50)),
        |page| format!("{} locations", page.len()),
        Missing::Fail,
    )
    .await;
    let location_id = locations.as_ref().and_then(|page| {
        // Large countries have Path of Legend data; regions such as Europe do
        // not. Prefer a few well-populated countries, then any country, then
        // any location as a last resort.
        const PREFERRED: &[&str] = &["BR", "US", "PT", "ES", "FR", "DE", "GB"];
        PREFERRED
            .iter()
            .find_map(|code| {
                page.items
                    .iter()
                    .find(|location| location.country_code.as_deref() == Some(*code))
                    .and_then(|location| location.id)
            })
            .or_else(|| {
                page.items
                    .iter()
                    .find(|location| {
                        location.is_country == Some(true) && location.country_code.is_some()
                    })
                    .and_then(|location| location.id)
            })
            .or_else(|| page.items.iter().find_map(|location| location.id))
    });

    let global = run(
        &mut rows,
        "global_tournaments.list",
        api.global_tournaments().list(),
        |tournaments| format!("{} tournaments", tournaments.len()),
        Missing::Fail,
    )
    .await;
    let global_tag = global.as_ref().and_then(|tournaments| {
        tournaments
            .iter()
            .find_map(|tournament| tournament.tag.clone())
    });

    let tournaments = run(
        &mut rows,
        "tournaments.search",
        api.tournaments()
            .search(TournamentSearch::new().name("Royale").limit(10)),
        |page| format!("{} results", page.len()),
        Missing::Fail,
    )
    .await;
    let tournament_tag = tournaments
        .as_ref()
        .and_then(|page| {
            page.items
                .iter()
                .find_map(|tournament| tournament.tag.clone())
        })
        .or_else(|| global_tag.clone());

    let clans = run(
        &mut rows,
        "clans.search",
        api.clans()
            .search(ClanSearch::new().name("Royale").min_members(40).limit(10)),
        |page| format!("{} results", page.len()),
        Missing::Fail,
    )
    .await;
    let clan_tag = clans.as_ref().and_then(|page| {
        page.items
            .iter()
            .filter(|clan| clan.members.unwrap_or_default() >= 40)
            .max_by_key(|clan| clan.clan_score.unwrap_or_default())
            .and_then(|clan| clan.tag.clone())
    });

    let mut player_tag = None;
    if let Some(tag) = clan_tag.as_deref() {
        run(
            &mut rows,
            "clans.get",
            api.clans().get(tag),
            |clan| {
                format!(
                    "{} with {} members",
                    clan.name.as_deref().unwrap_or("unnamed"),
                    clan.members.unwrap_or_default()
                )
            },
            Missing::Fail,
        )
        .await;

        let members = run(
            &mut rows,
            "clans.members",
            api.clans().members(tag, Paging::new().limit(10)),
            |page| format!("{} members", page.len()),
            Missing::Fail,
        )
        .await;
        player_tag = members
            .as_ref()
            .and_then(|page| page.items.iter().find_map(|member| member.tag.clone()));

        run(
            &mut rows,
            "clans.war_log",
            api.clans().war_log(tag, Paging::new().limit(5)),
            |page| format!("{} entries", page.len()),
            Missing::Ok("no classic-war history for this clan"),
        )
        .await;

        run(
            &mut rows,
            "clans.current_war",
            api.clans().current_war(tag),
            |war| {
                format!(
                    "unexpectedly available: state={}",
                    war.state.as_deref().unwrap_or("?")
                )
            },
            Missing::Ok("retired upstream (410 Gone)"),
        )
        .await;

        run(
            &mut rows,
            "clans.river_race_log",
            api.clans().river_race_log(tag, Paging::new().limit(5)),
            |page| format!("{} entries", page.len()),
            Missing::Ok("no river-race history for this clan"),
        )
        .await;

        run(
            &mut rows,
            "clans.current_river_race",
            api.clans().current_river_race(tag),
            |race| {
                format!(
                    "state={} clans={}",
                    race.state.as_deref().unwrap_or("?"),
                    race.clans.as_ref().map_or(0, Vec::len)
                )
            },
            Missing::Ok("this clan is not in a river race"),
        )
        .await;
    } else {
        let reason = "no clan tag discovered";
        for name in [
            "clans.get",
            "clans.members",
            "clans.war_log",
            "clans.current_war",
            "clans.river_race_log",
            "clans.current_river_race",
        ] {
            skip(&mut rows, name, reason);
        }
    }

    if let Some(tag) = player_tag.as_deref() {
        run(
            &mut rows,
            "players.get",
            api.players().get(tag),
            |player| {
                format!(
                    "{} trophies={}",
                    player.name.as_deref().unwrap_or("unnamed"),
                    player.trophies.unwrap_or_default()
                )
            },
            Missing::Fail,
        )
        .await;

        run(
            &mut rows,
            "players.upcoming_chests",
            api.players().upcoming_chests(tag),
            |chests| format!("{} chests", chests.len()),
            Missing::Ok("this player has no upcoming chests"),
        )
        .await;

        run(
            &mut rows,
            "players.battle_log",
            api.players().battle_log(tag),
            |battles| format!("{} battles", battles.len()),
            Missing::Ok("this player has no recent battles"),
        )
        .await;
    } else {
        let reason = "no player tag discovered";
        for name in [
            "players.get",
            "players.upcoming_chests",
            "players.battle_log",
        ] {
            skip(&mut rows, name, reason);
        }
    }

    if let Some(id) = location_id {
        run(
            &mut rows,
            "locations.get",
            api.locations().get(id),
            |location| {
                format!(
                    "{} ({})",
                    location.name.as_deref().unwrap_or("unnamed"),
                    location.country_code.as_deref().unwrap_or("region")
                )
            },
            Missing::Fail,
        )
        .await;

        run(
            &mut rows,
            "locations.clan_rankings",
            api.locations().clan_rankings(id, Paging::new().limit(10)),
            |page| format!("{} entries", page.len()),
            Missing::Fail,
        )
        .await;

        run(
            &mut rows,
            "locations.player_rankings",
            api.locations().player_rankings(id, Paging::new().limit(10)),
            |page| format!("{} entries (deprecated upstream)", page.len()),
            Missing::Fail,
        )
        .await;

        run(
            &mut rows,
            "locations.clan_war_rankings",
            api.locations()
                .clan_war_rankings(id, Paging::new().limit(10)),
            |page| format!("{} entries", page.len()),
            Missing::Fail,
        )
        .await;

        run(
            &mut rows,
            "locations.path_of_legend_players",
            api.locations()
                .path_of_legend_players(id, Paging::new().limit(10)),
            |page| format!("{} entries", page.len()),
            Missing::Fail,
        )
        .await;
    } else {
        let reason = "no location id discovered";
        for name in [
            "locations.get",
            "locations.clan_rankings",
            "locations.player_rankings",
            "locations.clan_war_rankings",
            "locations.path_of_legend_players",
        ] {
            skip(&mut rows, name, reason);
        }
    }

    let seasons_v2 = run(
        &mut rows,
        "locations.league_seasons_v2",
        api.locations().league_seasons_v2(),
        |seasons| format!("{} seasons", seasons.len()),
        Missing::Fail,
    )
    .await;

    let seasons = run(
        &mut rows,
        "locations.league_seasons",
        api.locations().league_seasons(),
        |seasons| format!("{} seasons", seasons.len()),
        Missing::Fail,
    )
    .await;

    let season_id = seasons_v2
        .as_ref()
        .and_then(|seasons| seasons.iter().rev().find_map(|season| season.id.clone()))
        .or_else(|| {
            seasons
                .as_ref()
                .and_then(|seasons| seasons.iter().rev().find_map(|season| season.id.clone()))
        });

    // The legacy league-season ranking endpoint only has data for historical
    // seasons; recent seasons answer 404. Use the oldest season for that check.
    let legacy_season_id = seasons_v2
        .as_ref()
        .and_then(|seasons| seasons.iter().find_map(|season| season.id.clone()))
        .or_else(|| {
            seasons
                .as_ref()
                .and_then(|seasons| seasons.iter().find_map(|season| season.id.clone()))
        });

    if let Some(id) = season_id.as_deref() {
        run(
            &mut rows,
            "locations.league_season",
            api.locations().league_season(id),
            |season| format!("id={}", season.id.as_deref().unwrap_or("?")),
            Missing::Fail,
        )
        .await;

        run(
            &mut rows,
            "locations.path_of_legend_season_rankings",
            api.locations()
                .path_of_legend_season_rankings(id, Paging::new().limit(10)),
            |page| format!("{} entries", page.len()),
            Missing::Ok("this season has no Path of Legend data"),
        )
        .await;
    } else {
        let reason = "no season id discovered";
        for name in [
            "locations.league_season",
            "locations.path_of_legend_season_rankings",
        ] {
            skip(&mut rows, name, reason);
        }
    }

    if let Some(id) = legacy_season_id.as_deref() {
        run(
            &mut rows,
            "locations.league_season_rankings",
            api.locations()
                .league_season_rankings(id, Paging::new().limit(10)),
            |page| format!("{} entries (legacy season {id})", page.len()),
            Missing::Ok("this historical season has no rankings"),
        )
        .await;
    } else {
        skip(
            &mut rows,
            "locations.league_season_rankings",
            "no historical season id discovered",
        );
    }

    if let Some(tag) = global_tag.as_deref() {
        run(
            &mut rows,
            "locations.global_tournament_rankings",
            api.locations()
                .global_tournament_rankings(tag, Paging::new().limit(10)),
            |page| format!("{} entries", page.len()),
            Missing::Ok("this tournament has no rankings yet"),
        )
        .await;
    } else {
        skip(
            &mut rows,
            "locations.global_tournament_rankings",
            "no global tournament tag discovered",
        );
    }

    if let Some(id) = leaderboard_id {
        run(
            &mut rows,
            "leaderboards.get",
            api.leaderboards().get(id, Paging::new().limit(10)),
            |page| format!("{} entries", page.len()),
            Missing::Fail,
        )
        .await;
    } else {
        skip(
            &mut rows,
            "leaderboards.get",
            "no leaderboard id discovered",
        );
    }

    if let Some((board_id, league_id)) = league_pair {
        run(
            &mut rows,
            "leaderboards.league",
            api.leaderboards()
                .league(board_id, league_id, Paging::new().limit(10)),
            |page| format!("{} entries", page.len()),
            Missing::Fail,
        )
        .await;
    } else {
        skip(
            &mut rows,
            "leaderboards.league",
            "no competitive league discovered",
        );
    }

    if let Some(tag) = tournament_tag.as_deref() {
        run(
            &mut rows,
            "tournaments.get",
            api.tournaments().get(tag),
            |tournament| {
                format!(
                    "{} status={}",
                    tournament.name.as_deref().unwrap_or("unnamed"),
                    tournament.status.as_deref().unwrap_or("?")
                )
            },
            Missing::Ok("this tournament disappeared after the search"),
        )
        .await;
    } else {
        skip(&mut rows, "tournaments.get", "no tournament tag discovered");
    }

    run(
        &mut rows,
        "raw.get",
        api.raw().get("/cards"),
        raw_summary,
        Missing::Fail,
    )
    .await;

    run(
        &mut rows,
        "raw.get_with",
        api.raw()
            .get_with("/clans", &[("name", "Royale"), ("limit", "1")]),
        raw_summary,
        Missing::Fail,
    )
    .await;

    let failed = rows.iter().filter(|row| row.status == Status::Fail).count();
    let skipped = rows.iter().filter(|row| row.status == Status::Skip).count();
    let expected = rows
        .iter()
        .filter(|row| row.status == Status::Expected)
        .count();
    let ok = rows.iter().filter(|row| row.status == Status::Ok).count();

    if json_output {
        let checks = rows
            .iter()
            .map(|row| {
                json!({
                    "check": row.name,
                    "status": row.status.label(),
                    "ms": row.ms,
                    "detail": row.detail,
                })
            })
            .collect::<Vec<_>>();
        let summary = json!({
            "target": base_url.as_deref().unwrap_or("https://api.clashroyale.com/v1"),
            "checks": rows.len(),
            "ok": ok,
            "expected": expected,
            "skipped": skipped,
            "failed": failed,
        });
        println!(
            "{}",
            serde_json::to_string(&json!({ "summary": summary, "results": checks }))
                .unwrap_or_else(|_| "{\"error\":\"could not serialize results\"}".to_owned())
        );
    } else {
        println!("Clash Royale live check (token loaded from the environment)");
        println!(
            "target: {}\n",
            base_url
                .as_deref()
                .unwrap_or("https://api.clashroyale.com/v1")
        );
        println!("{:<8} {:<42} {:>7}  detail", "status", "check", "time");
        for row in &rows {
            println!(
                "{:<8} {:<42} {:>7}  {}",
                row.status.label(),
                row.name,
                row.ms
                    .map(|ms| format!("{ms}ms"))
                    .unwrap_or_else(|| "-".to_owned()),
                row.detail
            );
        }
        println!(
            "\n{} checks: {ok} ok, {expected} expected, {skipped} skipped, {failed} failed",
            rows.len()
        );
        println!(
            "catalog: {} operations documented",
            catalog::endpoints().len()
        );
    }

    if failed == 0 {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

async fn run<T, F, D>(
    rows: &mut Vec<Row>,
    name: &'static str,
    future: F,
    describe: D,
    missing: Missing,
) -> Option<T>
where
    F: Future<Output = Result<T>>,
    D: FnOnce(&T) -> String,
{
    let started = Instant::now();
    let result = future.await;
    let ms = Some(started.elapsed().as_millis());

    match result {
        Ok(value) => {
            rows.push(Row {
                name,
                status: Status::Ok,
                ms,
                detail: describe(&value),
            });
            Some(value)
        }
        Err(error) if matches!(error.status(), Some(404 | 410)) => match missing {
            Missing::Fail => {
                rows.push(Row {
                    name,
                    status: Status::Fail,
                    ms,
                    detail: describe_error(&error),
                });
                None
            }
            Missing::Ok(reason) => {
                rows.push(Row {
                    name,
                    status: Status::Expected,
                    ms,
                    detail: reason.to_owned(),
                });
                None
            }
        },
        Err(error) => {
            rows.push(Row {
                name,
                status: Status::Fail,
                ms,
                detail: describe_error(&error),
            });
            None
        }
    }
}

fn skip(rows: &mut Vec<Row>, name: &'static str, reason: &'static str) {
    rows.push(Row {
        name,
        status: Status::Skip,
        ms: None,
        detail: reason.to_owned(),
    });
}

fn describe_error(error: &Error) -> String {
    if let Error::Decode { endpoint, source } = error {
        return format!("decode failed at {endpoint}: {source}");
    }
    if let Some(api) = error.api() {
        let reason = api.reason.as_deref().unwrap_or("api error");
        // Prefer the API's raw message: it names the rejected IP or the bad
        // parameter, which is more useful than our generic hint.
        let message = api
            .body
            .get("message")
            .and_then(Value::as_str)
            .or_else(|| api.message.lines().next())
            .unwrap_or("request failed");
        return format!("{} {reason}: {message}", api.status);
    }
    error.to_string()
}

fn json_u64(value: &Value) -> Option<u64> {
    value
        .as_u64()
        .or_else(|| value.as_str().and_then(|value| value.parse().ok()))
}

fn raw_summary(value: &Value) -> String {
    let items = value
        .get("items")
        .and_then(Value::as_array)
        .map_or(0, Vec::len);
    let support = value
        .get("supportItems")
        .and_then(Value::as_array)
        .map_or(0, Vec::len);
    if support > 0 {
        format!("{items} items, {support} support")
    } else {
        format!("{items} items")
    }
}
