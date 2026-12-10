# Clash Royale API — Rust

[![CI](https://github.com/AndreVarandas/clash-royale-api-rust/actions/workflows/ci.yml/badge.svg)](https://github.com/AndreVarandas/clash-royale-api-rust/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)
[![MSRV](https://img.shields.io/badge/MSRV-1.88-blue.svg)](#install)

An unofficial async Rust client for the **official Clash Royale API**
(<https://developer.clashroyale.com>), designed for humans **and AI coding
agents**.

It handles authentication, tag normalization, pagination, retries and errors,
and returns typed models that can be serialized straight back to JSON.

> This project is not affiliated with, endorsed, or sponsored by Supercell.
> You need your own token from the official developer portal.

---

## Why this crate

- **One obvious call per endpoint.** `api.cards().all()`,
  `api.players().get("#TAG")`, `api.clans().members("2PP", Paging::new())`.
- **AI-first discovery.** `catalog::endpoints()` lists every operation with its
  path, return type and a ready-to-use example. A coding agent can inspect it
  instead of guessing method names.
- **No data loss.** Every model keeps unknown JSON fields in `extra`, so a newer
  API never silently drops data.
- **JSON in, JSON out.** All models implement `Serialize`, ideal for caches,
  HTTP handlers and agent tools.
- **Idiomatic Rust.** Async-first, `Result`-based, strong `Tag` newtype, explicit
  `Paging`, builder configuration, feature flags.
- **Production plumbing.** Automatic retries with exponential backoff and
  `Retry-After`, configurable timeouts, structured errors with actionable hints.
- **No duplicated sync API.** One async implementation, composable with any
  Tokio application.

## Install

```bash
cargo add clash-royale-api-rust
```

The library requires Rust 1.88+ and a Tokio runtime (the API is async; there is
no blocking duplicate).

The library is imported as `clash_royale_api` (the package and library names
differ, which is normal on crates.io):

```rust
use clash_royale_api::{Client, Paging};
```

Or, in `Cargo.toml`:

```toml
[dependencies]
clash-royale-api-rust = "0.1"
tokio = { version = "1", features = ["macros", "rt-multi-thread"] }
```

## Authentication

Grab a free token at
[developer.clashroyale.com/#/account](https://developer.clashroyale.com/#/account).
Tokens are bound to IP addresses: whitelist the machine running the code, or
point the client at a proxy.

```rust
use clash_royale_api::Client;

#[tokio::main]
async fn main() -> clash_royale_api::Result<()> {
    let api = Client::from_env()?;          // CLASH_ROYALE_API_TOKEN
    // or: Client::new("my-token")?;
    // or: Client::builder().token("my-token").build()?;
    Ok(())
}
```

Both `CLASH_ROYALE_API_TOKEN` and `CLASH_ROYALE_TOKEN_API` are accepted.

## Quickstart

```rust
use clash_royale_api::{Client, Paging};

#[tokio::main]
async fn main() -> clash_royale_api::Result<()> {
    let api = Client::from_env()?;

    // Every card in the game, including support cards.
    let cards = api.cards().all().await?;
    println!("{} cards", cards.len_all());

    // Tags are normalized: "#LPP289", "LPP289", "lpp289" all work.
    let player = api.players().get("#LPP289").await?;
    println!(
        "{}: {:?} trophies",
        player.name.unwrap_or_default(),
        player.trophies
    );

    let clan = api.clans().get("2PP").await?;
    println!("{}: {:?} members", clan.name.unwrap_or_default(), clan.members);

    // Paged endpoints return a Page.
    let page = api.clans().members("2PP", Paging::new().limit(10)).await?;
    for member in &page.items {
        println!("{}", member.name.clone().unwrap_or_default());
    }

    // ...or fetch every remaining page at once.
    let everyone = page.all().await?;
    println!("{} members total", everyone.len());

    Ok(())
}
```

## Using it from a web service

`Client` is `Clone + Send + Sync + 'static`, so it fits axum state directly:

```rust
use axum::{extract::{Path, State}, http::StatusCode, routing::get, Json, Router};
use clash_royale_api::{Client, Player};

#[derive(Clone)]
struct AppState {
    api: Client,
}

async fn player(
    State(state): State<AppState>,
    Path(tag): Path<String>,
) -> Result<Json<Player>, (StatusCode, String)> {
    state
        .api
        .players()
        .get(&tag)
        .await
        .map(Json)
        .map_err(|error| (StatusCode::BAD_GATEWAY, error.to_string()))
}

let app = Router::new()
    .route("/players/{tag}", get(player))
    .with_state(AppState { api: Client::from_env()? });
```

A complete, compiled version with error mapping is in
[`examples/axum.rs`](examples/axum.rs):

```bash
cargo run --example axum
curl http://127.0.0.1:3000/players/%23LPP289
```

Build the client once, clone it per handler, and keep the token server-side.
For a public portal, add:

- **Caching** — cards, locations and leaderboards change slowly. Every model is
  `Serialize`, so an in-memory cache or Redis works without adapters.
- **A shared rate limiter** — the quota is per token/IP and retries do not
  create quota. Use one limiter across instances.
- **Timeouts and metrics** — configure `.timeout(...)`, enable the `tracing`
  feature, and alert on `403`, `429` and `5xx`.

## The AI-first part

Every operation is described in a static, machine-readable catalog:

```rust
for endpoint in clash_royale_api::catalog::endpoints() {
    println!(
        "{}.{} -> {} — {}",
        endpoint.resource, endpoint.method, endpoint.returns, endpoint.summary
    );
}

let cards = clash_royale_api::catalog::find("cards", "all").unwrap();
println!("{}", cards.usage);
// api.cards().all().await?
```

The repository also ships two agent-oriented files:

- [`llms.txt`](llms.txt) — a compact endpoint map and rule set, cheap to load
  into an agent context window;
- [`AGENTS.md`](AGENTS.md) — task-oriented recipes (get cards, list clan
  members, search clans, read a battle log, map errors).

Both describe the same API as the catalog. An agent can start with `llms.txt`,
then open the catalog entry it needs instead of reading the whole README.

## Common tasks

| Task | Call |
|---|---|
| All cards | `api.cards().all().await?` |
| One player | `api.players().get("LPP289").await?` |
| Player battle log | `api.players().battle_log("LPP289").await?` |
| Upcoming chests | `api.players().upcoming_chests("LPP289").await?` |
| One clan | `api.clans().get("2PP").await?` |
| Clan members | `api.clans().members("2PP", Paging::new()).await?` |
| All clan members | `api.clans().members("2PP", Paging::new()).await?.all().await?` |
| Current river race | `api.clans().current_river_race("2PP").await?` |
| Search clans | `api.clans().search(ClanSearch::new().name("Royale")).await?` |
| Locations | `api.locations().list(Paging::new()).await?` |
| Leaderboards | `api.leaderboards().list().await?` |
| Global tournaments | `api.global_tournaments().list().await?` |
| Unwrapped endpoint | `api.raw().get("/players/%232PP").await?` |

## Pagination

```rust
use clash_royale_api::{Client, Paging};

#[tokio::main]
async fn main() -> clash_royale_api::Result<()> {
    let api = Client::from_env()?;

    let first = api
        .clans()
        .members("2PP", Paging::new().limit(25))
        .await?;

    println!("{} members on this page", first.len());
    println!("more pages? {}", first.has_more());

    // Explicit next page:
    if let Some(next) = first.next_page().await? {
        println!("{} members on the next page", next.len());
    }

    // Or collect everything:
    let all = first.all().await?;
    println!("{} members total", all.len());

    Ok(())
}
```

`Page<T>` also implements `Serialize` as the original API response, so an axum
handler can return `Json(page)` directly. If you mutate the public `items`
field, serialize `items` yourself.

## Errors

```rust
use clash_royale_api::{ApiErrorKind, Client, Error};

#[tokio::main]
async fn main() -> clash_royale_api::Result<()> {
    let api = Client::from_env()?;

    match api.players().get("not a tag!").await {
        Ok(player) => println!("{:?}", player.name),
        Err(Error::InvalidTag { tag, hint }) => {
            eprintln!("bad tag {tag:?}: {hint}");
        }
        Err(error) if error.is_not_found() => {
            eprintln!("player not found");
        }
        Err(error) => {
            eprintln!(
                "kind={:?} status={:?}: {error}",
                error.kind().unwrap_or(ApiErrorKind::Unknown),
                error.status()
            );
        }
    }
    Ok(())
}
```

API errors expose `kind`, `status`, `reason`, `body` and a message with a
suggested next step. Throttled (`429`) and `5xx` responses are retried
automatically; `Retry-After` is honoured and capped.

## Configuration

```rust
use std::time::Duration;
use clash_royale_api::Client;

fn main() -> Result<(), clash_royale_api::Error> {
    let api = Client::builder()
        .token("my-token")
        .base_url("https://proxy.royaleapi.dev/v1")
        .timeout(Duration::from_secs(15))
        .max_retries(5)
        .retry_backoff(Duration::from_millis(500))
        .max_retry_delay(Duration::from_secs(30))
        .build()?;
    let _ = api;
    Ok(())
}
```

Bring your own `reqwest::Client` with `.http_client(client)`; its settings win
and the token becomes optional, which is useful behind an authenticating proxy.

The base URL must use HTTPS. Plain HTTP is accepted only for loopback test
servers, and URLs containing credentials are rejected — pass the token through
`.token(...)` or the environment instead.

## Models

All response models live in `clash_royale_api::models` and are re-exported at the
crate root. Every model:

- implements `Serialize` + `Deserialize`;
- stores unknown fields in `extra` (`model.extra.get("futureField")`);
- uses `Option` for fields the API may omit.

```rust
use clash_royale_api::Client;

#[tokio::main]
async fn main() -> clash_royale_api::Result<()> {
    let api = Client::from_env()?;
    let player = api.players().get("LPP289").await?;

    let json = serde_json::to_value(&player).expect("player is serializable");
    println!("{}", serde_json::to_string_pretty(&json).expect("valid JSON"));
    Ok(())
}
```

## Feature flags

| Feature | Default | Description |
|---|---|---|
| `rustls-tls` | yes | Use rustls for HTTPS. |
| `native-tls` | no | Use the platform TLS stack instead. |
| `tracing` | no | Emit per-request debug events and retry logs. |
| `cli` | no | Build the `clash-royale` binary (adds `clap`). |

```toml
[dependencies]
clash-royale-api-rust = { version = "0.1", features = ["tracing"] }
```

## Command-line tool

The optional `cli` feature builds `clash-royale`, a small, agent-friendly
binary. It speaks JSON when piped, so agents and scripts can parse it without
writing Rust.

```bash
cargo install clash-royale-api-rust --features cli
# or, from a checkout:
cargo run --features cli --bin clash-royale -- catalog
```

```bash
export CLASH_ROYALE_API_TOKEN="your-token"

clash-royale catalog --json          # every operation, with a usage example
clash-royale doctor                  # is the token valid and the IP allowed?
clash-royale cards --json            # everything, including support cards
clash-royale player '#LPP289'        # table in a terminal, JSON when piped
clash-royale battles '#LPP289' --jsonl
clash-royale members '2PP' --all --jsonl
clash-royale search-clans 'Royale' --min-members 40 --json
clash-royale raw /players/%232PP --json
```

Output rules:

- **`--json`** pretty JSON, **`--jsonl`** one object per line,
  **`--table`** force a table. With no flag, the CLI prints a table to a
  terminal and JSON when piped.
- **Stable exit codes:** `0` success, `2` usage/tag/token/config error, `3` API
  error, `4` network or decode error.
- **Errors are JSON too** (`{"error": {...}}`) on stderr, so agents can parse
  them.
- No prompts, no colour, and the token comes only from the environment.
- `--base-url` must use HTTPS; plain HTTP is accepted only for loopback test
  servers, matching the library.

## Examples

```bash
export CLASH_ROYALE_API_TOKEN="your-token"
cargo run --example cards
cargo run --example player -- LPP289
cargo run --example catalog          # no token or network needed
cargo run --example axum             # web-service shape
```

## Security

- The token is never printed by `Debug`, never accepted as a CLI argument, and
  the CLI reads it only from the environment.
- `raw()` is GET-only and rejects absolute URLs, queries, fragments and path
  traversal, so untrusted input cannot redirect the token.
- Base URLs must use HTTPS; plain HTTP is accepted only for loopback test
  servers.
- `#![forbid(unsafe_code)]`, no `unsafe` blocks, and a small dependency tree.
- Please report vulnerabilities privately — see [`SECURITY.md`](SECURITY.md).

## License

MIT — see [LICENSE](LICENSE).
