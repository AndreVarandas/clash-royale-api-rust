# AGENTS.md — Clash Royale API (Rust)

> For coding agents. Compact endpoint map and rules: [`llms.txt`](llms.txt).
> Human docs: [`README.md`](README.md). This crate is an async Rust client for
> the official Clash Royale API; it is not affiliated with Supercell.

## 30-second version

```rust
use clash_royale_api::{Client, Paging};

#[tokio::main]
async fn main() -> clash_royale_api::Result<()> {
    let api = Client::from_env()?;              // CLASH_ROYALE_API_TOKEN
    let cards = api.cards().all().await?;        // every card
    let player = api.players().get("#2PP").await?;
    let page = api.clans().members("2PP", Paging::new().limit(50)).await?;
    let all_members = page.all().await?;
    let _ = (cards, player, all_members);
    Ok(())
}
```

Rules:

1. `.await` every client call and propagate the `Result` with `?`.
2. Pass tags raw (`2PP`, `#2PP`, `%232PP`, `" 2pp "`); never hand-encode `#`.
3. Paginated methods take `Paging`; `Paging::new()` means API defaults.
4. Model fields are `Option`; do not unwrap blindly.
5. Unknown JSON fields are kept in `model.extra`; use them instead of dropping data.
6. Never print, log or commit the token or the `Authorization` header.

## Discover instead of guessing

```rust
for endpoint in clash_royale_api::catalog::endpoints() {
    println!("{}.{} -> {}", endpoint.resource, endpoint.method, endpoint.returns);
    println!("  {}", endpoint.usage);            // ready-to-adapt call
}

let endpoint = clash_royale_api::catalog::find("cards", "all").unwrap();
assert_eq!(endpoint.usage, "api.cards().all().await?");
```

The full method/return map is in [`llms.txt`](llms.txt). Do not invent method
names; if the catalog lacks an operation, use `api.raw().get(path).await?`.

## Task recipes

| User asks for | Use |
|---|---|
| All cards | `api.cards().all().await?` |
| One player | `api.players().get(tag).await?` |
| Player battles | `api.players().battle_log(tag).await?` |
| Upcoming chests | `api.players().upcoming_chests(tag).await?` |
| One clan | `api.clans().get(tag).await?` |
| Clan members | `api.clans().members(tag, Paging::new()).await?` |
| All clan members | `api.clans().members(tag, Paging::new()).await?.all().await?` |
| Current river race | `api.clans().current_river_race(tag).await?` |
| Search clans | `api.clans().search(ClanSearch::new().name("Royale")).await?` |
| Search tournaments | `api.tournaments().search(TournamentSearch::new().name("Royale")).await?` |
| Locations | `api.locations().list(Paging::new()).await?` |
| Leaderboards | `api.leaderboards().list().await?` |
| Global tournaments | `api.global_tournaments().list().await?` |
| Unwrapped GET | `api.raw().get("/players/%232PP").await?` |

## Setup in another project

```toml
[dependencies]
clash-royale-api-rust = "0.1"
tokio = { version = "1", features = ["macros", "rt-multi-thread"] }
serde_json = "1"
```

```bash
export CLASH_ROYALE_API_TOKEN="your-token"
```

If the IP is not whitelisted, point at the proxy:

```rust
let api = Client::builder()
    .token(token)
    .base_url("https://proxy.royaleapi.dev/v1")
    .build()?;
```

## Pagination checklist

- `Page<T>`: `items`, `cursors`, `raw`, `len()`, `is_empty()`, `has_more()`,
  `next_page()`, `all()` and `into_items()`. It also implements
  `Deref<Target=[T]>`, `IntoIterator` and `Serialize` (as the original response,
  so `Json(page)` works in axum).
- `page.all().await?` collects all remaining pages and stops on a repeated cursor.
- `Paging::new().limit(n).after(cursor).before(cursor)`.
- Search structs (`ClanSearch`, `TournamentSearch`) expose `.limit()`, `.after()`,
  `.before()` directly.

## Error checklist

- `Error::InvalidTag { .. }` means local validation failed; **no request was made**.
- `Error::Api(ApiError)` exposes `kind`, `status`, `reason`, `body`, `message`.
- Helpers: `is_not_found()`, `is_authentication()`, `is_rate_limited()`,
  `is_maintenance()`.
- `429` and `5xx` are retried automatically; do not write another retry loop.
- `403` usually means a bad token **or** an IP that is not whitelisted. Surface
  the message; tell the user to check the developer portal or use a proxy.
- `410` means Supercell removed the endpoint; remove the call.

## When you cannot write Rust

Use the CLI instead of generating a Rust project:

```bash
clash-royale catalog --json
clash-royale doctor
clash-royale cards --json
clash-royale player '#2PP' --json
clash-royale members '2PP' --all --jsonl
clash-royale search-clans 'Royale' --json
```

- Ask for `--json` or `--jsonl`; never scrape the table.
- Errors are JSON on stderr; branch on exit codes (`0` ok, `2` usage/tag/token,
  `3` API, `4` network/decode).
- Token only via `CLASH_ROYALE_API_TOKEN`; never as an argument.
- Capture real responses as fixtures: `clash-royale player '#TAG' --json >
  tests/fixtures/player.json`.

## Security rules

- The token is read from the environment and redacted from `Debug`; keep it that way.
- `raw()` rejects absolute URLs, query strings, fragments and path traversal.
  Do not add an escape hatch that bypasses this for untrusted input.
- A web app should hold one `Client`, clone it into state, cache responses and
  keep the token server-side. See `examples/axum.rs`.
- Do not log request headers, tokens, or entire environment maps.

## Testing agent-written code

Use `wiremock` and point the client at the mock server:

```rust
let server = wiremock::MockServer::start().await;
let api = clash_royale_api::Client::builder()
    .token("test-token")
    .base_url(server.uri())
    .build()?;
```

No real token or network access is needed. See `tests/client.rs` (auth,
retries, pagination, error mapping, path validation) and `tests/cli.rs`
(end-to-end binary tests).

## Releases

- Use Conventional Commits for commit and PR titles (`feat:`, `fix:`, `docs:`...).
- Do not bump the version or edit `CHANGELOG.md` by hand: `release-plz` opens a
  release PR, and merging it publishes to crates.io and creates the tag/release.
- `release_always = false` means only a merged release PR publishes.

## Do not

- Do not hand-roll `%23` encoding; `Tag` and every resource method do it.
- Do not `.unwrap()` API calls in application code.
- Do not deserialize into `serde_json::Value` unless you need the raw body.
- Do not duplicate resource methods with `reqwest` directly; use `raw()` first.
- Do not expose the token to a browser, a log, a URL, or source control.
