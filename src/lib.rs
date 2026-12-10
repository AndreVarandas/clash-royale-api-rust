//! An unofficial, async-first Rust client for the
//! [official Clash Royale API](https://developer.clashroyale.com).
//!
//! This crate is designed to be easy for both humans and AI agents to discover
//! and use:
//!
//! - one obvious method per endpoint (`client.cards().all()`,
//!   `client.players().get("#TAG")`, ...);
//! - typed models that serialize back to JSON, so unknown fields are never lost;
//! - a machine-readable [`catalog`] of every supported operation;
//! - actionable errors, automatic retries, and strong domain types like [`Tag`].
//!
//! # Quickstart
//!
//! ```no_run
//! use clash_royale_api::{Client, Paging};
//!
//! #[tokio::main]
//! async fn main() -> clash_royale_api::Result<()> {
//!     // Reads CLASH_ROYALE_API_TOKEN (or CLASH_ROYALE_TOKEN_API).
//!     let api = Client::from_env()?;
//!
//!     // Tags are normalized for you: "2pp", "#2PP" and " 2PP " all work.
//!     let clan = api.clans().get("2PP").await?;
//!     println!("{} has {} members", clan.name.unwrap_or_default(), clan.members.unwrap_or(0));
//!
//!     // Every card, including support cards.
//!     let cards = api.cards().all().await?;
//!     println!("{} cards", cards.len_all());
//!
//!     // Paged endpoints return a Page. Fetch one page or all of them.
//!     let page = api.clans().members("2PP", Paging::new().limit(10)).await?;
//!     let all_members = page.all().await?;
//!     println!("{} members", all_members.len());
//!     Ok(())
//! }
//! ```
//!
//! # For AI agents
//!
//! The fastest way to discover the API is [`catalog::endpoints()`]. Each entry
//! contains the resource, method, HTTP path, return type and a ready-to-use
//! example. The repository also ships `llms.txt` (a compact endpoint map) and
//! `AGENTS.md` (task-oriented recipes).
//!
//! # Authentication
//!
//! Every request needs a token from
//! <https://developer.clashroyale.com/#/account>. Tokens are bound to IP
//! addresses, so either whitelist the machine running the code or point the
//! client at a proxy:
//!
//! ```no_run
//! # use clash_royale_api::Client;
//! let api = Client::builder()
//!     .token("my-token")
//!     .base_url("https://proxy.royaleapi.dev/v1")
//!     .build()?;
//! # Ok::<(), clash_royale_api::Error>(())
//! ```
//!
//! # Retries
//!
//! Throttled (`429`) and server-error (`5xx`) responses are retried with
//! exponential backoff, honouring `Retry-After` when present. Retries are
//! configurable through [`ClientBuilder`].
//!
//! # Security
//!
//! Tokens are redacted from `Debug`, [`Client::raw`] rejects absolute URLs and
//! path traversal, and the base URL must use HTTPS (plain HTTP is allowed only
//! for loopback test servers). The crate forbids `unsafe` code. See
//! `SECURITY.md` in the repository for the threat model and reporting process.
//!
//! # Web services
//!
//! [`Client`] is `Clone + Send + Sync + 'static`: build it once at startup and
//! clone it into your web framework's state. See `examples/axum.rs` for an axum
//! service with error mapping.

#![forbid(unsafe_code)]
#![warn(missing_docs)]
#![warn(clippy::all)]
#![allow(clippy::module_name_repetitions)]

pub mod catalog;
mod client;
mod error;
pub mod models;
mod pagination;
pub mod resources;
mod tag;
mod transport;

pub use client::{Client, ClientBuilder};
pub use error::{ApiError, ApiErrorKind, Error, Result};
pub use models::*;
pub use pagination::{Cursors, Page, Paging};
pub use resources::{
    Cards, ClanSearch, Clans, Events, GlobalTournaments, Leaderboards, Locations, Players, Raw,
    TournamentSearch, Tournaments,
};
pub use tag::Tag;

/// The types most applications need.
///
/// ```
/// use clash_royale_api::prelude::*;
/// ```
pub mod prelude {
    pub use crate::catalog;
    pub use crate::models::*;
    pub use crate::resources::*;
    pub use crate::{
        ApiError, ApiErrorKind, Client, ClientBuilder, Cursors, Error, Page, Paging, Result, Tag,
    };
}
