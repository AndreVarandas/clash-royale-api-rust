//! Player models: profiles, battles, and upcoming chests.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::common::{Arena, BadgeUrls, Extras, GameMode, IconUrls, Localized};

/// The clan a player belongs to, in miniature.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct PlayerClan {
    /// Clan badge id.
    pub badge_id: Option<u64>,
    /// Clan tag.
    pub tag: Option<String>,
    /// Clan name.
    pub name: Option<String>,
    /// Clan badge image URLs.
    pub badge_urls: Option<BadgeUrls>,
    /// Any additional fields returned by the API.
    #[serde(flatten)]
    pub extra: Extras,
}

/// A card in a player's collection or deck, with its level.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct PlayerItemLevel {
    /// Card id.
    pub id: Option<u64>,
    /// Card name.
    pub name: Option<Localized>,
    /// Card rarity (`COMMON`, `RARE`, `EPIC`, `LEGENDARY`, `CHAMPION`).
    pub rarity: Option<String>,
    /// Number of copies owned.
    pub count: Option<u64>,
    /// Current level.
    pub level: Option<u32>,
    /// Current star level.
    pub star_level: Option<u32>,
    /// Current evolution level.
    pub evolution_level: Option<u32>,
    /// Maximum level for this card.
    pub max_level: Option<u32>,
    /// Elixir cost.
    pub elixir_cost: Option<u32>,
    /// Maximum evolution level.
    pub max_evolution_level: Option<u32>,
    /// Whether the card is currently in the deck (battle-log entries only).
    pub used: Option<bool>,
    /// Card icon image URLs.
    pub icon_urls: Option<IconUrls>,
    /// Any additional fields returned by the API.
    #[serde(flatten)]
    pub extra: Extras,
}

/// One round inside a battle.
///
/// The API currently sends undocumented fields here; they are preserved in
/// [`PlayerBattleRound::extra`].
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct PlayerBattleRound {
    /// Any fields returned by the API.
    #[serde(flatten)]
    pub extra: Extras,
}

/// One player's side of a battle.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct PlayerBattleData {
    /// Player tag.
    pub tag: Option<String>,
    /// Player name.
    pub name: Option<String>,
    /// Crowns earned.
    pub crowns: Option<u32>,
    /// Remaining king-tower hit points.
    pub king_tower_hit_points: Option<i32>,
    /// Remaining princess-tower hit points.
    pub princess_towers_hit_points: Option<Vec<i32>>,
    /// Elixir leaked.
    pub elixir_leaked: Option<f64>,
    /// Global rank at battle time.
    pub global_rank: Option<u64>,
    /// Trophies before the battle.
    pub starting_trophies: Option<i32>,
    /// Trophy change after the battle.
    pub trophy_change: Option<i32>,
    /// The player's clan.
    pub clan: Option<PlayerClan>,
    /// Cards used.
    pub cards: Option<Vec<PlayerItemLevel>>,
    /// Support cards used.
    pub support_cards: Option<Vec<PlayerItemLevel>>,
    /// Rounds played, when the battle had several rounds.
    pub rounds: Option<Vec<PlayerBattleRound>>,
    /// Any additional fields returned by the API.
    #[serde(flatten)]
    pub extra: Extras,
}

/// A battle modifier applied to one side.
///
/// The API currently sends undocumented fields here; they are preserved in
/// [`PlayerBattleAugment::extra`].
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct PlayerBattleAugment {
    /// Any fields returned by the API.
    #[serde(flatten)]
    pub extra: Extras,
}

/// One recent battle from a player's battle log.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Battle {
    /// Battle type (`PVP`, `RIVER_RACE_PVP`, `PATH_OF_LEGEND`, ...).
    #[serde(rename = "type")]
    pub battle_type: Option<String>,
    /// When the battle happened.
    pub battle_time: Option<String>,
    /// Arena where the battle happened.
    pub arena: Option<Arena>,
    /// Game mode.
    pub game_mode: Option<GameMode>,
    /// The requested player's team.
    pub team: Option<Vec<PlayerBattleData>>,
    /// The opposing team.
    pub opponent: Option<Vec<PlayerBattleData>>,
    /// League number.
    pub league_number: Option<u32>,
    /// Tournament tag, when this was a tournament battle.
    pub tournament_tag: Option<String>,
    /// Tournament title, when this was a tournament battle.
    pub tournament_title: Option<String>,
    /// Challenge title, when this was a challenge battle.
    pub challenge_title: Option<String>,
    /// Challenge id, when this was a challenge battle.
    pub challenge_id: Option<u64>,
    /// Challenge wins before this battle.
    pub challenge_win_count_before: Option<u32>,
    /// Deck selection mode.
    pub deck_selection: Option<String>,
    /// Whether this was a ladder tournament.
    pub is_ladder_tournament: Option<bool>,
    /// Whether this was a hosted match.
    pub is_hosted_match: Option<bool>,
    /// Event tag, when this belonged to an event.
    pub event_tag: Option<String>,
    /// Boat battle side (`A`, `B`, ...).
    pub boat_battle_side: Option<String>,
    /// Whether the boat battle was won.
    pub boat_battle_won: Option<bool>,
    /// New towers destroyed.
    pub new_towers_destroyed: Option<u32>,
    /// Previously destroyed towers.
    pub prev_towers_destroyed: Option<u32>,
    /// Towers remaining.
    pub remaining_towers: Option<u32>,
    /// Battle modifiers.
    pub modifiers: Option<Vec<PlayerBattleAugment>>,
    /// Any additional fields returned by the API.
    #[serde(flatten)]
    pub extra: Extras,
}

impl Battle {
    /// Crowns earned by the requested player.
    #[must_use]
    pub fn crowns_for(&self) -> Option<u32> {
        self.team.as_ref()?.first()?.crowns
    }

    /// Crowns earned by the opponent.
    #[must_use]
    pub fn crowns_against(&self) -> Option<u32> {
        self.opponent.as_ref()?.first()?.crowns
    }

    /// Trophy delta for the requested player, when this was a trophy battle.
    #[must_use]
    pub fn trophy_change(&self) -> Option<i32> {
        self.team.as_ref()?.first()?.trophy_change
    }
}

/// A player's result in one league season.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct LeagueSeasonResult {
    /// Best trophies in the season.
    pub best_trophies: Option<u32>,
    /// Final rank.
    pub rank: Option<u64>,
    /// Season id.
    pub id: Option<String>,
    /// Trophies at the end of the season.
    pub trophies: Option<u32>,
    /// Any additional fields returned by the API.
    #[serde(flatten)]
    pub extra: Extras,
}

/// A player's result in one Path of Legend season.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct PathOfLegendSeasonResult {
    /// Final rank.
    pub rank: Option<u64>,
    /// League number.
    pub league_number: Option<u32>,
    /// Trophies at the end of the season.
    pub trophies: Option<u32>,
    /// Any additional fields returned by the API.
    #[serde(flatten)]
    pub extra: Extras,
}

/// A player's league history across seasons.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct PlayerLeagueStatistics {
    /// Current season result.
    pub current_season: Option<LeagueSeasonResult>,
    /// Previous season result.
    pub previous_season: Option<LeagueSeasonResult>,
    /// Best season result.
    pub best_season: Option<LeagueSeasonResult>,
    /// Any additional fields returned by the API.
    #[serde(flatten)]
    pub extra: Extras,
}

/// A player's progress in one game mode or season track.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct PlayerProgress {
    /// Current arena.
    pub arena: Option<Arena>,
    /// Current trophies.
    pub trophies: Option<u32>,
    /// Personal best trophies.
    pub best_trophies: Option<u32>,
    /// Any additional fields returned by the API.
    #[serde(flatten)]
    pub extra: Extras,
}

/// Progress towards a player achievement.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct PlayerAchievementProgress {
    /// Any fields returned by the API.
    #[serde(flatten)]
    pub extra: Extras,
}

/// A badge earned by a player.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct PlayerAchievementBadge {
    /// Progress towards the next level.
    pub progress: Option<u64>,
    /// Maximum level of the badge.
    pub max_level: Option<u32>,
    /// Target progress for the next level.
    pub target: Option<u64>,
    /// Current badge level.
    pub level: Option<u32>,
    /// Badge name.
    pub name: Option<String>,
    /// Badge icon URLs.
    pub icon_urls: Option<IconUrls>,
    /// Any additional fields returned by the API.
    #[serde(flatten)]
    pub extra: Extras,
}

/// A player profile: stats, deck, badges, and clan.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Player {
    /// Player tag.
    pub tag: Option<String>,
    /// Player name.
    pub name: Option<String>,
    /// Experience level.
    pub exp_level: Option<u32>,
    /// Current trophies.
    pub trophies: Option<u32>,
    /// Personal best trophies.
    pub best_trophies: Option<u32>,
    /// Total wins.
    pub wins: Option<u32>,
    /// Total losses.
    pub losses: Option<u32>,
    /// Total battles.
    pub battle_count: Option<u32>,
    /// Three-crown wins.
    pub three_crown_wins: Option<u32>,
    /// Cards won in challenges.
    pub challenge_cards_won: Option<u32>,
    /// Maximum wins in a challenge.
    pub challenge_max_wins: Option<u32>,
    /// Cards won in tournaments.
    pub tournament_cards_won: Option<u32>,
    /// Battles played in tournaments.
    pub tournament_battle_count: Option<u32>,
    /// Clan role (`MEMBER`, `LEADER`, `ADMIN`, `COLEADER`, ...).
    pub role: Option<String>,
    /// Cards donated.
    pub donations: Option<u32>,
    /// Cards received.
    pub donations_received: Option<u32>,
    /// Lifetime donations.
    pub total_donations: Option<u32>,
    /// War-day wins.
    pub war_day_wins: Option<u32>,
    /// Cards collected for the clan.
    pub clan_cards_collected: Option<u32>,
    /// The player's clan.
    pub clan: Option<PlayerClan>,
    /// Current arena.
    pub arena: Option<Arena>,
    /// League statistics.
    pub league_statistics: Option<PlayerLeagueStatistics>,
    /// Achievement badges.
    pub badges: Option<Vec<PlayerAchievementBadge>>,
    /// Achievement progress.
    pub achievements: Option<Vec<PlayerAchievementProgress>>,
    /// All owned cards.
    pub cards: Option<Vec<PlayerItemLevel>>,
    /// Support cards.
    pub support_cards: Option<Vec<PlayerItemLevel>>,
    /// Current battle deck.
    pub current_deck: Option<Vec<PlayerItemLevel>>,
    /// Current deck's support cards.
    pub current_deck_support_cards: Option<Vec<PlayerItemLevel>>,
    /// Favourite card.
    pub current_favourite_card: Option<PlayerItemLevel>,
    /// Current Path of Legend season result.
    pub current_path_of_legend_season_result: Option<PathOfLegendSeasonResult>,
    /// Last Path of Legend season result.
    pub last_path_of_legend_season_result: Option<PathOfLegendSeasonResult>,
    /// Best Path of Legend season result.
    pub best_path_of_legend_season_result: Option<PathOfLegendSeasonResult>,
    /// Star points.
    pub star_points: Option<u64>,
    /// Experience points in the current level.
    pub exp_points: Option<u64>,
    /// Lifetime experience points.
    pub total_exp_points: Option<u64>,
    /// Card collection level.
    pub collection_level: Option<u32>,
    /// King tower level.
    pub king_tower_level: Option<u32>,
    /// Current win/lose streak.
    pub current_win_lose_streak: Option<i32>,
    /// Legacy trophy-road high score.
    pub legacy_trophy_road_high_score: Option<u32>,
    /// Progress per game mode / season track.
    pub progress: Option<BTreeMap<String, PlayerProgress>>,
    /// Any additional fields returned by the API.
    #[serde(flatten)]
    pub extra: Extras,
}

/// An upcoming reward chest.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Chest {
    /// Chest name.
    pub name: Option<Localized>,
    /// Position in the upcoming-chest queue.
    pub index: Option<u32>,
    /// Chest icon URLs.
    pub icon_urls: Option<IconUrls>,
    /// Any additional fields returned by the API.
    #[serde(flatten)]
    pub extra: Extras,
}

/// The chests a player will open next, in order.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct UpcomingChests {
    /// Chests in the order the player will receive them.
    pub items: Option<Vec<Chest>>,
    /// Any additional fields returned by the API.
    #[serde(flatten)]
    pub extra: Extras,
}

impl UpcomingChests {
    /// Iterate over the chests, treating a missing list as empty.
    pub fn iter(&self) -> std::slice::Iter<'_, Chest> {
        self.items.as_deref().unwrap_or_default().iter()
    }

    /// Number of upcoming chests.
    #[must_use]
    pub fn len(&self) -> usize {
        self.items.as_ref().map_or(0, Vec::len)
    }

    /// Whether the player has no upcoming chests.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

impl<'a> IntoIterator for &'a UpcomingChests {
    type Item = &'a Chest;
    type IntoIter = std::slice::Iter<'a, Chest>;

    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}
