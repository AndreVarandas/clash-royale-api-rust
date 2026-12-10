//! Resource handles grouped by domain.
//!
//! Resources are cheap views over a shared [`Client`](crate::Client). Obtain
//! them from the client and call one method per endpoint:
//!
//! ```no_run
//! # async fn example() -> clash_royale_api::Result<()> {
//! # let api = clash_royale_api::Client::from_env()?;
//! let cards = api.cards().all().await?;
//! let player = api.players().get("#LPP289").await?;
//! let clan = api.clans().get("2PP").await?;
//! # Ok(())
//! # }
//! ```

mod cards;
mod clans;
mod events;
mod global_tournaments;
mod leaderboards;
mod locations;
mod players;
mod raw;
mod tournaments;

pub use cards::Cards;
pub use clans::{ClanSearch, Clans};
pub use events::Events;
pub use global_tournaments::GlobalTournaments;
pub use leaderboards::Leaderboards;
pub use locations::Locations;
pub use players::Players;
pub use raw::Raw;
pub use tournaments::{TournamentSearch, Tournaments};

use serde::de::DeserializeOwned;
use serde_json::Value;

use crate::error::{Error, Result};
use crate::pagination::{cursors_from_raw, NextPage, Page, Paging};
use crate::tag::Tag;
use crate::transport::{SharedTransport, Transport};

/// Parse a tag and turn it into an encoded URL path segment.
pub(crate) fn tag_segment(tag: impl AsRef<str>) -> Result<String> {
    Ok(Tag::parse(tag)?.path_segment())
}

/// Validate a season id before it is interpolated into a path.
///
/// Season ids are short slugs such as `2024-01`. Rejecting separators and
/// percent-encoding keeps caller-controlled values from changing the endpoint.
pub(crate) fn validate_season(season_id: &str) -> Result<()> {
    let valid = !season_id.is_empty()
        && season_id.chars().all(|character| {
            character.is_ascii_alphanumeric() || matches!(character, '-' | '_' | '.')
        });
    if valid {
        Ok(())
    } else {
        Err(Error::Config(format!(
            "invalid season id {season_id:?}: expected letters, digits, '-', '_' or '.'"
        )))
    }
}

/// Add a query parameter only when it has a value.
pub(crate) fn push_param<T: ToString>(
    params: &mut Vec<(String, String)>,
    key: &str,
    value: Option<T>,
) {
    if let Some(value) = value {
        params.push((key.to_owned(), value.to_string()));
    }
}

/// Convert [`Paging`] into query parameters.
pub(crate) fn paging_params(paging: &Paging) -> Vec<(String, String)> {
    let mut params = Vec::new();
    push_param(&mut params, "limit", paging.limit);
    push_param(&mut params, "after", paging.after.clone());
    push_param(&mut params, "before", paging.before.clone());
    params
}

/// GET a single JSON object and decode it into `T`.
pub(crate) async fn fetch_model<T>(
    transport: &Transport,
    path: &str,
    params: Vec<(String, String)>,
) -> Result<T>
where
    T: DeserializeOwned,
{
    let raw = transport.get_json(path, &params).await?;
    decode(raw, path)
}

/// GET a JSON array (or an object with an `items` array) and decode each item.
pub(crate) async fn fetch_list<T>(
    transport: &Transport,
    path: &str,
    params: Vec<(String, String)>,
) -> Result<Vec<T>>
where
    T: DeserializeOwned,
{
    let raw = transport.get_json(path, &params).await?;
    let items = match raw {
        Value::Array(items) => items,
        Value::Object(mut object) => match object.remove("items") {
            Some(Value::Array(items)) => items,
            _ => Vec::new(),
        },
        _ => Vec::new(),
    };
    decode_items(items, path)
}

/// GET one page of results, remembering how to fetch the next page.
pub(crate) async fn fetch_page<T>(
    transport: &SharedTransport,
    path: &str,
    params: Vec<(String, String)>,
    items_key: &'static str,
) -> Result<Page<T>>
where
    T: DeserializeOwned,
{
    let raw = transport.get_json(path, &params).await?;

    let items = match &raw {
        Value::Array(items) => items.clone(),
        Value::Object(object) => object
            .get(items_key)
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default(),
        _ => Vec::new(),
    };
    let items = decode_items(items, path)?;
    let cursors = cursors_from_raw(&raw);

    let next = cursors
        .as_ref()
        .and_then(|cursors| cursors.after.clone())
        .map(|after| {
            let mut next_params: Vec<(String, String)> = params
                .into_iter()
                .filter(|(key, _)| key != "after" && key != "before")
                .collect();
            next_params.push(("after".to_owned(), after));
            NextPage::new(transport.clone(), path.to_owned(), next_params, items_key)
        });

    Ok(Page::new(items, cursors, raw, next))
}

fn decode<T: DeserializeOwned>(raw: Value, path: &str) -> Result<T> {
    serde_json::from_value(raw).map_err(|source| Error::Decode {
        endpoint: path.to_owned(),
        source,
    })
}

fn decode_items<T: DeserializeOwned>(items: Vec<Value>, path: &str) -> Result<Vec<T>> {
    items.into_iter().map(|item| decode(item, path)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn season_ids_cannot_escape_the_endpoint() {
        assert!(validate_season("2024-01").is_ok());
        assert!(validate_season("2024_01.v2").is_ok());

        for bad in ["", "../players", "a/b", "a?b", "a#b", "a%b"] {
            assert!(
                matches!(validate_season(bad), Err(Error::Config(_))),
                "{bad:?} should be rejected"
            );
        }
    }
}
