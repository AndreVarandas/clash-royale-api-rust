//! Ranking models for locations and seasons.

use serde::{Deserialize, Serialize};

use super::common::{Arena, BadgeUrls, Extras};

/// A clan in miniature, as it appears in rankings.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct PlayerRankingClan {
    /// Badge id.
    pub badge_id: Option<u64>,
    /// Clan tag.
    pub tag: Option<String>,
    /// Clan name.
    pub name: Option<String>,
    /// Badge image URLs.
    pub badge_urls: Option<BadgeUrls>,
    /// Any additional fields returned by the API.
    #[serde(flatten)]
    pub extra: Extras,
}

/// A player on a location or season leaderboard.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct PlayerRanking {
    /// Player tag.
    pub tag: Option<String>,
    /// Player name.
    pub name: Option<String>,
    /// Experience level.
    pub exp_level: Option<u32>,
    /// Current rank.
    pub rank: Option<u32>,
    /// Previous rank.
    pub previous_rank: Option<u32>,
    /// Trophies.
    pub trophies: Option<u32>,
    /// The player's clan.
    pub clan: Option<PlayerRankingClan>,
    /// Current arena.
    pub arena: Option<Arena>,
    /// Any additional fields returned by the API.
    #[serde(flatten)]
    pub extra: Extras,
}

/// A player on a Path of Legend leaderboard.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct PlayerPathOfLegendRanking {
    /// Player tag.
    pub tag: Option<String>,
    /// Player name.
    pub name: Option<String>,
    /// Experience level.
    pub exp_level: Option<u32>,
    /// Current rank.
    pub rank: Option<u32>,
    /// Elo rating.
    pub elo_rating: Option<i64>,
    /// The player's clan.
    pub clan: Option<PlayerRankingClan>,
    /// Any additional fields returned by the API.
    #[serde(flatten)]
    pub extra: Extras,
}
