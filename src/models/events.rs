//! Leaderboard and event models.

use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::common::{Extras, Localized};
use super::players::PlayerClan;

/// A leaderboard available for the current trophy-road season.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Leaderboard {
    /// Leaderboard id.
    pub id: Option<u64>,
    /// Leaderboard name.
    pub name: Option<Localized>,
    /// Leagues inside this leaderboard, when it is competitive.
    pub leagues: Option<Vec<Value>>,
    /// Any additional fields returned by the API.
    #[serde(flatten)]
    pub extra: Extras,
}

/// A player on a trophy-road leaderboard.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct LeaderboardEntry {
    /// Player tag.
    pub tag: Option<String>,
    /// Player name.
    pub name: Option<String>,
    /// Score on the leaderboard.
    pub score: Option<u64>,
    /// Current rank.
    pub rank: Option<u32>,
    /// When the entry was last updated.
    pub updated: Option<String>,
    /// The player's clan.
    pub clan: Option<PlayerClan>,
    /// Any additional fields returned by the API.
    #[serde(flatten)]
    pub extra: Extras,
}

/// An ongoing in-game event, with its localized title and description.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct TrailEvent {
    /// Event title.
    pub title: Option<Localized>,
    /// Event description.
    pub description: Option<Localized>,
    /// Event tag.
    pub event_tag: Option<String>,
    /// Any additional fields returned by the API.
    #[serde(flatten)]
    pub extra: Extras,
}
