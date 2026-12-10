//! Clan models: rosters, wars, and river races.

use serde::{Deserialize, Serialize};

use super::common::{Arena, BadgeUrls, Extras, Location};

/// A single member of a clan.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct ClanMember {
    /// Member tag.
    pub tag: Option<String>,
    /// Member name.
    pub name: Option<String>,
    /// Clan role.
    pub role: Option<String>,
    /// Experience level.
    pub exp_level: Option<u32>,
    /// Current trophies.
    pub trophies: Option<u32>,
    /// Rank inside the clan.
    pub clan_rank: Option<u32>,
    /// Previous rank inside the clan.
    pub previous_clan_rank: Option<u32>,
    /// Cards donated.
    pub donations: Option<u32>,
    /// Cards received.
    pub donations_received: Option<u32>,
    /// Clan chest points contributed.
    pub clan_chest_points: Option<u32>,
    /// Last time the member was seen.
    pub last_seen: Option<String>,
    /// Current arena.
    pub arena: Option<Arena>,
    /// Any additional fields returned by the API.
    #[serde(flatten)]
    pub extra: Extras,
}

/// A clan: its roster, its score, and everything public about it.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Clan {
    /// Clan tag.
    pub tag: Option<String>,
    /// Clan name.
    pub name: Option<String>,
    /// Clan description.
    pub description: Option<String>,
    /// Clan type (`OPEN`, `INVITE_ONLY`, `CLOSED`).
    #[serde(rename = "type")]
    pub clan_type: Option<String>,
    /// Badge id.
    pub badge_id: Option<u64>,
    /// Badge image URLs.
    pub badge_urls: Option<BadgeUrls>,
    /// Clan score.
    pub clan_score: Option<u32>,
    /// Clan war trophies.
    pub clan_war_trophies: Option<u32>,
    /// Clan location.
    pub location: Option<Location>,
    /// Trophies required to join.
    pub required_trophies: Option<u32>,
    /// Weekly donation requirement.
    pub donations_per_week: Option<u32>,
    /// Number of members.
    pub members: Option<u32>,
    /// Clan chest status.
    pub clan_chest_status: Option<String>,
    /// Clan chest level.
    pub clan_chest_level: Option<u32>,
    /// Maximum clan chest level.
    pub clan_chest_max_level: Option<u32>,
    /// Clan chest points.
    pub clan_chest_points: Option<u32>,
    /// The full member list, when the API includes it.
    pub member_list: Option<Vec<ClanMember>>,
    /// Any additional fields returned by the API.
    #[serde(flatten)]
    pub extra: Extras,
}

/// A clan as it appears on a location's leaderboard.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct ClanRanking {
    /// Badge id.
    pub badge_id: Option<u64>,
    /// Clan score.
    pub clan_score: Option<u32>,
    /// Number of members.
    pub members: Option<u32>,
    /// Clan location.
    pub location: Option<Location>,
    /// Clan tag.
    pub tag: Option<String>,
    /// Clan name.
    pub name: Option<String>,
    /// Current rank.
    pub rank: Option<u32>,
    /// Previous rank.
    pub previous_rank: Option<u32>,
    /// Badge image URLs.
    pub badge_urls: Option<BadgeUrls>,
    /// Any additional fields returned by the API.
    #[serde(flatten)]
    pub extra: Extras,
}

/// A clan taking part in a classic clan war.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct ClanWarClan {
    /// Crowns earned.
    pub crowns: Option<u32>,
    /// Badge id.
    pub badge_id: Option<u64>,
    /// Clan score.
    pub clan_score: Option<u32>,
    /// Clan name.
    pub name: Option<String>,
    /// Clan tag.
    pub tag: Option<String>,
    /// Number of participants.
    pub participants: Option<u32>,
    /// Battles played.
    pub battles_played: Option<u32>,
    /// Wins.
    pub wins: Option<u32>,
    /// Any additional fields returned by the API.
    #[serde(flatten)]
    pub extra: Extras,
}

/// One player's contribution to a clan war.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct ClanWarParticipant {
    /// Player tag.
    pub tag: Option<String>,
    /// Player name.
    pub name: Option<String>,
    /// Cards earned.
    pub cards_earned: Option<u32>,
    /// Battles played.
    pub battles_played: Option<u32>,
    /// Wins.
    pub wins: Option<u32>,
    /// Collection-day battles played.
    pub collection_day_battles_played: Option<u32>,
    /// Total battles.
    pub number_of_battles: Option<u32>,
    /// Any additional fields returned by the API.
    #[serde(flatten)]
    pub extra: Extras,
}

/// A clan's standing in a clan-war entry.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct ClanWarStanding {
    /// Trophy change from the war.
    pub trophy_change: Option<i32>,
    /// The clan.
    pub clan: Option<ClanWarClan>,
    /// Any additional fields returned by the API.
    #[serde(flatten)]
    pub extra: Extras,
}

/// One war in a clan's war log.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct ClanWarLogEntry {
    /// Participating clans and their results.
    pub standings: Option<Vec<ClanWarStanding>>,
    /// Season id.
    pub season_id: Option<u32>,
    /// Participant contributions.
    pub participants: Option<Vec<ClanWarParticipant>>,
    /// When the war was created.
    pub created_date: Option<String>,
    /// Any additional fields returned by the API.
    #[serde(flatten)]
    pub extra: Extras,
}

/// The classic clan war happening right now.
///
/// Classic wars were retired upstream; the endpoint normally answers `410
/// Gone`. Use [`Clan::clan_war_trophies`] or the river-race endpoints instead.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct CurrentClanWar {
    /// War state (`NOT_IN_WAR`, `COLLECTION_DAY`, `WAR_DAY`, ...).
    pub state: Option<String>,
    /// The requested clan.
    pub clan: Option<ClanWarClan>,
    /// Participant contributions.
    pub participants: Option<Vec<ClanWarParticipant>>,
    /// All clans in the war.
    pub clans: Option<Vec<ClanWarClan>>,
    /// Collection-day end time.
    pub collection_end_time: Option<String>,
    /// War end time.
    pub war_end_time: Option<String>,
    /// Any additional fields returned by the API.
    #[serde(flatten)]
    pub extra: Extras,
}

impl CurrentClanWar {
    /// Whether the clan is currently part of a war.
    #[must_use]
    pub fn is_in_war(&self) -> bool {
        !matches!(
            self.state.as_deref(),
            None | Some("CLAN_NOT_FOUND" | "ACCESS_DENIED" | "NOT_IN_WAR")
        )
    }
}

/// One player's contribution to a river race.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct RiverRaceParticipant {
    /// Player tag.
    pub tag: Option<String>,
    /// Player name.
    pub name: Option<String>,
    /// Fame earned.
    pub fame: Option<u32>,
    /// Repair points earned.
    pub repair_points: Option<u32>,
    /// Boat attacks.
    pub boat_attacks: Option<u32>,
    /// Decks used.
    pub decks_used: Option<u32>,
    /// Decks used today.
    pub decks_used_today: Option<u32>,
    /// Any additional fields returned by the API.
    #[serde(flatten)]
    pub extra: Extras,
}

/// A clan taking part in a river race (Clan Wars 2).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct RiverRaceClan {
    /// Badge id.
    pub badge_id: Option<u64>,
    /// Clan score.
    pub clan_score: Option<u32>,
    /// Clan name.
    pub name: Option<String>,
    /// Clan tag.
    pub tag: Option<String>,
    /// Fame earned.
    pub fame: Option<u32>,
    /// Repair points earned.
    pub repair_points: Option<u32>,
    /// When the clan finished the race.
    pub finish_time: Option<String>,
    /// Participant contributions.
    pub participants: Option<Vec<RiverRaceParticipant>>,
    /// Points earned in the current period.
    pub period_points: Option<u32>,
    /// Any additional fields returned by the API.
    #[serde(flatten)]
    pub extra: Extras,
}

impl RiverRaceClan {
    /// The score to sort by during a race.
    ///
    /// Mid-race the API reports `fame` as 0 and keeps the live score in
    /// `periodPoints`; after the race the two coincide.
    #[must_use]
    pub fn points(&self) -> u32 {
        self.period_points.or(self.fame).unwrap_or(0)
    }
}

/// A clan's standing in a river-race week.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct RiverRaceStanding {
    /// Rank in the race.
    pub rank: Option<u32>,
    /// Trophy change from the race.
    pub trophy_change: Option<i32>,
    /// The clan.
    pub clan: Option<RiverRaceClan>,
    /// Any additional fields returned by the API.
    #[serde(flatten)]
    pub extra: Extras,
}

/// One week of a clan's river-race history.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct RiverRaceLogEntry {
    /// Participating clans and their results.
    pub standings: Option<Vec<RiverRaceStanding>>,
    /// Season id.
    pub season_id: Option<u32>,
    /// When the race was created.
    pub created_date: Option<String>,
    /// Section index.
    pub section_index: Option<u32>,
    /// Any additional fields returned by the API.
    #[serde(flatten)]
    pub extra: Extras,
}

/// One day's progress inside a river-race period.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct PeriodLogEntry {
    /// Any fields returned by the API.
    #[serde(flatten)]
    pub extra: Extras,
}

/// A river-race period's progress log.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct PeriodLog {
    /// Period index.
    pub period_index: Option<u32>,
    /// Daily entries.
    pub items: Option<Vec<PeriodLogEntry>>,
    /// Any additional fields returned by the API.
    #[serde(flatten)]
    pub extra: Extras,
}

/// The river race happening right now.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct CurrentRiverRace {
    /// Race state (`MATCHMAKING`, `MATCHED`, `FULL`, `ENDED`, ...).
    pub state: Option<String>,
    /// The requested clan.
    pub clan: Option<RiverRaceClan>,
    /// All clans in the race.
    pub clans: Option<Vec<RiverRaceClan>>,
    /// Collection-day end time.
    pub collection_end_time: Option<String>,
    /// War end time.
    pub war_end_time: Option<String>,
    /// Section index.
    pub section_index: Option<u32>,
    /// Period index.
    pub period_index: Option<u32>,
    /// Period type (`TRAINING`, `WAR_DAY`, `COLOSSEUM`).
    pub period_type: Option<String>,
    /// Progress logs per period.
    pub period_logs: Option<Vec<PeriodLog>>,
    /// Any additional fields returned by the API.
    #[serde(flatten)]
    pub extra: Extras,
}

impl CurrentRiverRace {
    /// The requested clan, picked out of the race standings.
    #[must_use]
    pub fn our_clan(&self) -> Option<&RiverRaceClan> {
        self.clan.as_ref()
    }
}
