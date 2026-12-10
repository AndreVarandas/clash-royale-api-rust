//! Typed models for every response.
//!
//! Every model:
//!
//! - implements `Serialize` and `Deserialize`, so it can be turned into JSON for
//!   an API response, a cache, or an AI agent;
//! - keeps unknown fields in [`Extras`], so a newer API does not silently lose
//!   data;
//! - uses `Option` for fields the API may omit.

mod cards;
mod clans;
mod common;
mod events;
mod players;
mod rankings;
mod tournaments;

pub use cards::{Card, CardList};
pub use clans::{
    Clan, ClanMember, ClanRanking, ClanWarClan, ClanWarLogEntry, ClanWarParticipant,
    ClanWarStanding, CurrentClanWar, CurrentRiverRace, PeriodLog, PeriodLogEntry, RiverRaceClan,
    RiverRaceLogEntry, RiverRaceParticipant, RiverRaceStanding,
};
pub use common::{Arena, BadgeUrls, Extras, GameMode, IconUrls, LeagueSeason, Localized, Location};
pub use events::{Leaderboard, LeaderboardEntry, TrailEvent};
pub use players::{
    Battle, Chest, LeagueSeasonResult, PathOfLegendSeasonResult, Player, PlayerAchievementBadge,
    PlayerAchievementProgress, PlayerBattleAugment, PlayerBattleData, PlayerBattleRound,
    PlayerClan, PlayerItemLevel, PlayerLeagueStatistics, PlayerProgress, UpcomingChests,
};
pub use rankings::{PlayerPathOfLegendRanking, PlayerRanking, PlayerRankingClan};
pub use tournaments::{
    LadderTournament, LadderTournamentRanking, SurvivalMilestoneReward, Tournament,
    TournamentHeader, TournamentMember,
};
