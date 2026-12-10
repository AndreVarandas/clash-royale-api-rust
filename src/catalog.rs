//! A machine-readable catalog of every supported operation.
//!
//! AI agents can call [`endpoints`] (or [`Client::catalog`](crate::Client::catalog))
//! to discover what the crate can do without guessing method names:
//!
//! ```
//! for endpoint in clash_royale_api::catalog::endpoints() {
//!     println!("{}.{} -> {}", endpoint.resource, endpoint.method, endpoint.returns);
//! }
//!
//! let cards = clash_royale_api::catalog::find("cards", "all").unwrap();
//! assert_eq!(cards.path, "/cards");
//! ```

/// One supported API operation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Endpoint {
    /// Resource accessor on [`Client`](crate::Client), e.g. `"clans"`.
    pub resource: &'static str,
    /// Method name on the resource, e.g. `"members"`.
    pub method: &'static str,
    /// HTTP path relative to the API base URL.
    pub path: &'static str,
    /// What the operation returns, in Rust type terms.
    pub returns: &'static str,
    /// Whether the result is a [`Page`](crate::Page).
    pub paginated: bool,
    /// A one-sentence description.
    pub summary: &'static str,
    /// A ready-to-adapt call, including `.await`.
    pub usage: &'static str,
}

/// Every operation supported by this crate.
pub const ENDPOINTS: &[Endpoint] = &[
    // clans
    Endpoint {
        resource: "clans",
        method: "get",
        path: "/clans/{tag}",
        returns: "Clan",
        paginated: false,
        summary: "Get a clan by tag.",
        usage: "api.clans().get(\"2PP\").await?",
    },
    Endpoint {
        resource: "clans",
        method: "search",
        path: "/clans",
        returns: "Page<Clan>",
        paginated: true,
        summary: "Search clans by name, location, members, and score.",
        usage: "api.clans().search(ClanSearch::new().name(\"Royale\")).await?",
    },
    Endpoint {
        resource: "clans",
        method: "members",
        path: "/clans/{tag}/members",
        returns: "Page<ClanMember>",
        paginated: true,
        summary: "List a clan's members.",
        usage: "api.clans().members(\"2PP\", Paging::new().limit(50)).await?",
    },
    Endpoint {
        resource: "clans",
        method: "war_log",
        path: "/clans/{tag}/warlog",
        returns: "Page<ClanWarLogEntry>",
        paginated: true,
        summary: "Classic clan-war history, newest first.",
        usage: "api.clans().war_log(\"2PP\", Paging::new()).await?",
    },
    Endpoint {
        resource: "clans",
        method: "current_war",
        path: "/clans/{tag}/currentwar",
        returns: "CurrentClanWar",
        paginated: false,
        summary: "Current classic war (retired upstream; usually 410 Gone).",
        usage: "api.clans().current_war(\"2PP\").await?",
    },
    Endpoint {
        resource: "clans",
        method: "river_race_log",
        path: "/clans/{tag}/riverracelog",
        returns: "Page<RiverRaceLogEntry>",
        paginated: true,
        summary: "River-race (Clan Wars 2) history, week by week.",
        usage: "api.clans().river_race_log(\"2PP\", Paging::new()).await?",
    },
    Endpoint {
        resource: "clans",
        method: "current_river_race",
        path: "/clans/{tag}/currentriverrace",
        returns: "CurrentRiverRace",
        paginated: false,
        summary: "The clan's current river race.",
        usage: "api.clans().current_river_race(\"2PP\").await?",
    },
    // players
    Endpoint {
        resource: "players",
        method: "get",
        path: "/players/{tag}",
        returns: "Player",
        paginated: false,
        summary: "Get a player profile by tag.",
        usage: "api.players().get(\"#LPP289\").await?",
    },
    Endpoint {
        resource: "players",
        method: "upcoming_chests",
        path: "/players/{tag}/upcomingchests",
        returns: "UpcomingChests",
        paginated: false,
        summary: "The chests the player will open next, in order.",
        usage: "api.players().upcoming_chests(\"#LPP289\").await?",
    },
    Endpoint {
        resource: "players",
        method: "battle_log",
        path: "/players/{tag}/battlelog",
        returns: "Vec<Battle>",
        paginated: false,
        summary: "The player's recent battles, newest first.",
        usage: "api.players().battle_log(\"#LPP289\").await?",
    },
    // cards
    Endpoint {
        resource: "cards",
        method: "all",
        path: "/cards",
        returns: "CardList",
        paginated: false,
        summary: "Every card in the game, including support cards.",
        usage: "api.cards().all().await?",
    },
    // events
    Endpoint {
        resource: "events",
        method: "list",
        path: "/events",
        returns: "Vec<TrailEvent>",
        paginated: false,
        summary: "Current in-game events with localized titles.",
        usage: "api.events().list().await?",
    },
    // tournaments
    Endpoint {
        resource: "tournaments",
        method: "search",
        path: "/tournaments",
        returns: "Page<TournamentHeader>",
        paginated: true,
        summary: "Search tournaments by name.",
        usage: "api.tournaments().search(TournamentSearch::new().name(\"Royale\")).await?",
    },
    Endpoint {
        resource: "tournaments",
        method: "get",
        path: "/tournaments/{tag}",
        returns: "Tournament",
        paginated: false,
        summary: "Get one tournament by tag, members included.",
        usage: "api.tournaments().get(\"2PP\").await?",
    },
    // global tournaments
    Endpoint {
        resource: "global_tournaments",
        method: "list",
        path: "/globaltournaments",
        returns: "Vec<LadderTournament>",
        paginated: false,
        summary: "Global tournaments anyone can join right now.",
        usage: "api.global_tournaments().list().await?",
    },
    // locations
    Endpoint {
        resource: "locations",
        method: "list",
        path: "/locations",
        returns: "Page<Location>",
        paginated: true,
        summary: "List all available locations.",
        usage: "api.locations().list(Paging::new()).await?",
    },
    Endpoint {
        resource: "locations",
        method: "get",
        path: "/locations/{locationId}",
        returns: "Location",
        paginated: false,
        summary: "Get one location by id.",
        usage: "api.locations().get(27000038).await?",
    },
    Endpoint {
        resource: "locations",
        method: "clan_rankings",
        path: "/locations/{locationId}/rankings/clans",
        returns: "Page<ClanRanking>",
        paginated: true,
        summary: "Clan leaderboard for a location.",
        usage: "api.locations().clan_rankings(27000038, Paging::new()).await?",
    },
    Endpoint {
        resource: "locations",
        method: "player_rankings",
        path: "/locations/{locationId}/rankings/players",
        returns: "Page<PlayerRanking>",
        paginated: true,
        summary: "Player leaderboard for a location (deprecated upstream).",
        usage: "api.locations().player_rankings(27000038, Paging::new()).await?",
    },
    Endpoint {
        resource: "locations",
        method: "clan_war_rankings",
        path: "/locations/{locationId}/rankings/clanwars",
        returns: "Page<ClanRanking>",
        paginated: true,
        summary: "Clan war leaderboard for a location.",
        usage: "api.locations().clan_war_rankings(27000038, Paging::new()).await?",
    },
    Endpoint {
        resource: "locations",
        method: "path_of_legend_players",
        path: "/locations/{locationId}/pathoflegend/players",
        returns: "Page<PlayerPathOfLegendRanking>",
        paginated: true,
        summary: "Path of Legend player rankings for a location.",
        usage: "api.locations().path_of_legend_players(27000038, Paging::new()).await?",
    },
    Endpoint {
        resource: "locations",
        method: "path_of_legend_season_rankings",
        path: "/locations/global/pathoflegend/{seasonId}/rankings/players",
        returns: "Page<PlayerPathOfLegendRanking>",
        paginated: true,
        summary: "Top Path of Legend players for a season, globally.",
        usage: "api.locations().path_of_legend_season_rankings(\"2024-09\", Paging::new()).await?",
    },
    Endpoint {
        resource: "locations",
        method: "league_seasons",
        path: "/locations/global/seasons",
        returns: "Vec<LeagueSeason>",
        paginated: false,
        summary: "List top-player league seasons.",
        usage: "api.locations().league_seasons().await?",
    },
    Endpoint {
        resource: "locations",
        method: "league_seasons_v2",
        path: "/locations/global/seasonsV2",
        returns: "Vec<LeagueSeason>",
        paginated: false,
        summary: "List league seasons with unique ids and end times.",
        usage: "api.locations().league_seasons_v2().await?",
    },
    Endpoint {
        resource: "locations",
        method: "league_season",
        path: "/locations/global/seasons/{seasonId}",
        returns: "LeagueSeason",
        paginated: false,
        summary: "Get one league season by id.",
        usage: "api.locations().league_season(\"2024-09\").await?",
    },
    Endpoint {
        resource: "locations",
        method: "league_season_rankings",
        path: "/locations/global/seasons/{seasonId}/rankings/players",
        returns: "Page<PlayerRanking>",
        paginated: true,
        summary: "Top player rankings for a league season.",
        usage: "api.locations().league_season_rankings(\"2024-09\", Paging::new()).await?",
    },
    Endpoint {
        resource: "locations",
        method: "global_tournament_rankings",
        path: "/locations/global/rankings/tournaments/{tag}",
        returns: "Page<LadderTournamentRanking>",
        paginated: true,
        summary: "Rankings of a global tournament.",
        usage: "api.locations().global_tournament_rankings(\"2PP\", Paging::new()).await?",
    },
    // leaderboards
    Endpoint {
        resource: "leaderboards",
        method: "list",
        path: "/leaderboards",
        returns: "Vec<Leaderboard>",
        paginated: false,
        summary: "List all trophy-road leaderboards.",
        usage: "api.leaderboards().list().await?",
    },
    Endpoint {
        resource: "leaderboards",
        method: "get",
        path: "/leaderboard/{leaderboardId}",
        returns: "Page<LeaderboardEntry>",
        paginated: true,
        summary: "The players on one leaderboard.",
        usage: "api.leaderboards().get(0, Paging::new()).await?",
    },
    Endpoint {
        resource: "leaderboards",
        method: "league",
        path: "/leaderboard/{leaderboardId}/leagues/{leagueId}",
        returns: "Page<LeaderboardEntry>",
        paginated: true,
        summary: "The players on one competitive league.",
        usage: "api.leaderboards().league(0, 1, Paging::new()).await?",
    },
    // raw
    Endpoint {
        resource: "raw",
        method: "get",
        path: "{any}",
        returns: "serde_json::Value",
        paginated: false,
        summary: "Call any endpoint directly.",
        usage: "api.raw().get(\"/players/%232PP\").await?",
    },
    Endpoint {
        resource: "raw",
        method: "get_with",
        path: "{any}",
        returns: "serde_json::Value",
        paginated: false,
        summary: "Call any endpoint with query parameters.",
        usage: "api.raw().get_with(\"/clans\", &[(\"name\", \"Royale\")]).await?",
    },
];

/// Every operation supported by this crate.
#[must_use]
pub fn endpoints() -> &'static [Endpoint] {
    ENDPOINTS
}

/// Find one operation by resource and method name.
#[must_use]
pub fn find(resource: &str, method: &str) -> Option<&'static Endpoint> {
    ENDPOINTS
        .iter()
        .find(|endpoint| endpoint.resource == resource && endpoint.method == method)
}

/// Iterate over the operations of one resource.
pub fn for_resource(resource: &str) -> impl Iterator<Item = &'static Endpoint> + '_ {
    ENDPOINTS
        .iter()
        .filter(move |endpoint| endpoint.resource == resource)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn entries_are_complete_and_unique() {
        let mut seen = HashSet::new();
        for endpoint in endpoints() {
            assert!(!endpoint.resource.is_empty());
            assert!(!endpoint.method.is_empty());
            assert!(!endpoint.path.is_empty());
            assert!(!endpoint.returns.is_empty());
            assert!(!endpoint.summary.is_empty());
            assert!(!endpoint.usage.is_empty());
            assert!(
                seen.insert((endpoint.resource, endpoint.method)),
                "duplicate catalog entry: {}.{}",
                endpoint.resource,
                endpoint.method
            );
        }
    }

    #[test]
    fn common_tasks_are_easy_to_find() {
        assert_eq!(find("cards", "all").unwrap().returns, "CardList");
        assert_eq!(find("players", "get").unwrap().path, "/players/{tag}");
        assert!(find("clans", "members").unwrap().paginated);
        assert_eq!(for_resource("players").count(), 3);
    }
}
