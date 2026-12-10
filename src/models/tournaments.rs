//! Tournament models: searchable tournaments and global ladder tournaments.

use serde::{Deserialize, Serialize};

use super::common::{Extras, GameMode, Localized};
use super::players::PlayerClan;

/// A player in a tournament, with their score.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct TournamentMember {
    /// Player tag.
    pub tag: Option<String>,
    /// Player name.
    pub name: Option<String>,
    /// Score.
    pub score: Option<u64>,
    /// Current rank.
    pub rank: Option<u32>,
    /// Previous rank.
    pub previous_rank: Option<u32>,
    /// The player's clan.
    pub clan: Option<PlayerClan>,
    /// Any additional fields returned by the API.
    #[serde(flatten)]
    pub extra: Extras,
}

/// A full tournament, members included.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Tournament {
    /// Tournament tag.
    pub tag: Option<String>,
    /// Tournament name.
    pub name: Option<String>,
    /// Tournament description.
    pub description: Option<String>,
    /// Status (`IN_PREPARATION`, `IN_PROGRESS`, `ENDED`).
    pub status: Option<String>,
    /// Type (`OPEN`, `PASSWORD_PROTECTED`).
    #[serde(rename = "type")]
    pub tournament_type: Option<String>,
    /// Creation time.
    pub created_time: Option<String>,
    /// Start time.
    pub started_time: Option<String>,
    /// End time.
    pub ended_time: Option<String>,
    /// Preparation duration in seconds.
    pub preparation_duration: Option<u64>,
    /// Tournament duration in seconds.
    pub duration: Option<u64>,
    /// Current capacity.
    pub capacity: Option<u32>,
    /// Maximum capacity.
    pub max_capacity: Option<u32>,
    /// Level cap.
    pub level_cap: Option<u32>,
    /// Cards awarded for first place.
    pub first_place_card_prize: Option<u32>,
    /// Game mode.
    pub game_mode: Option<GameMode>,
    /// Tournament members.
    pub members_list: Option<Vec<TournamentMember>>,
    /// Any additional fields returned by the API.
    #[serde(flatten)]
    pub extra: Extras,
}

/// A tournament as it appears in search results.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct TournamentHeader {
    /// Tournament tag.
    pub tag: Option<String>,
    /// Tournament name.
    pub name: Option<String>,
    /// Tournament description.
    pub description: Option<String>,
    /// Status (`IN_PREPARATION`, `IN_PROGRESS`, `ENDED`).
    pub status: Option<String>,
    /// Type (`OPEN`, `PASSWORD_PROTECTED`).
    #[serde(rename = "type")]
    pub tournament_type: Option<String>,
    /// Creation time.
    pub created_time: Option<String>,
    /// Start time.
    pub started_time: Option<String>,
    /// End time.
    pub ended_time: Option<String>,
    /// Preparation duration in seconds.
    pub preparation_duration: Option<u64>,
    /// Tournament duration in seconds.
    pub duration: Option<u64>,
    /// Current capacity.
    pub capacity: Option<u32>,
    /// Maximum capacity.
    pub max_capacity: Option<u32>,
    /// Level cap.
    pub level_cap: Option<u32>,
    /// Cards awarded for first place.
    pub first_place_card_prize: Option<u32>,
    /// Game mode.
    pub game_mode: Option<GameMode>,
    /// Any additional fields returned by the API.
    #[serde(flatten)]
    pub extra: Extras,
}

/// A reward granted at a milestone of a global tournament.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct SurvivalMilestoneReward {
    /// Chest type.
    pub chest: Option<String>,
    /// Reward rarity.
    pub rarity: Option<String>,
    /// Resource type.
    pub resource: Option<String>,
    /// Reward type.
    #[serde(rename = "type")]
    pub reward_type: Option<String>,
    /// Amount awarded.
    pub amount: Option<u64>,
    /// Consumable name.
    pub consumable_name: Option<String>,
    /// Wins required for this milestone.
    pub wins: Option<u32>,
    /// Any additional fields returned by the API.
    #[serde(flatten)]
    pub extra: Extras,
}

/// A global tournament everybody can join.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct LadderTournament {
    /// Tournament tag.
    pub tag: Option<String>,
    /// Tournament title.
    pub title: Option<Localized>,
    /// Start time.
    pub start_time: Option<String>,
    /// End time.
    pub end_time: Option<String>,
    /// Game mode.
    pub game_mode: Option<GameMode>,
    /// Maximum losses allowed.
    pub max_losses: Option<u32>,
    /// Tournament level.
    pub tournament_level: Option<u32>,
    /// Minimum experience level.
    pub min_exp_level: Option<u32>,
    /// Maximum rank that receives the top reward.
    pub max_top_reward_rank: Option<u32>,
    /// Milestone rewards.
    pub milestone_rewards: Option<Vec<SurvivalMilestoneReward>>,
    /// Free-tier rewards.
    pub free_tier_rewards: Option<Vec<SurvivalMilestoneReward>>,
    /// Top-rank rewards.
    pub top_rank_reward: Option<Vec<SurvivalMilestoneReward>>,
    /// Any additional fields returned by the API.
    #[serde(flatten)]
    pub extra: Extras,
}

/// A player's standing in a global tournament.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct LadderTournamentRanking {
    /// Player tag.
    pub tag: Option<String>,
    /// Player name.
    pub name: Option<String>,
    /// Current rank.
    pub rank: Option<u32>,
    /// Previous rank.
    pub previous_rank: Option<u32>,
    /// Wins.
    pub wins: Option<u32>,
    /// Losses.
    pub losses: Option<u32>,
    /// Any additional fields returned by the API.
    #[serde(flatten)]
    pub extra: Extras,
}
