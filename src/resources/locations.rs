//! Location and season leaderboard endpoints.

use std::sync::Arc;

use super::{fetch_list, fetch_model, fetch_page, paging_params, tag_segment, validate_season};
use crate::error::Result;
use crate::models::{
    ClanRanking, LadderTournamentRanking, LeagueSeason, Location, PlayerPathOfLegendRanking,
    PlayerRanking,
};
use crate::pagination::{Page, Paging};
use crate::transport::Transport;

/// Locations (countries and regions) and every leaderboard tied to them.
#[derive(Debug, Clone)]
pub struct Locations {
    pub(crate) transport: Arc<Transport>,
}

impl Locations {
    pub(crate) fn new(transport: Arc<Transport>) -> Self {
        Self { transport }
    }

    /// List all available locations.
    ///
    /// # Errors
    ///
    /// Returns an error when the request or decoding fails.
    pub async fn list(&self, paging: Paging) -> Result<Page<Location>> {
        fetch_page(
            &self.transport,
            "locations",
            paging_params(&paging),
            "items",
        )
        .await
    }

    /// Get one location by id.
    ///
    /// # Errors
    ///
    /// Returns an error when the request or decoding fails.
    pub async fn get(&self, location_id: u64) -> Result<Location> {
        fetch_model(
            &self.transport,
            &format!("locations/{location_id}"),
            Vec::new(),
        )
        .await
    }

    /// Clan leaderboard for a location.
    ///
    /// # Errors
    ///
    /// Returns an error when the request or decoding fails.
    pub async fn clan_rankings(
        &self,
        location_id: u64,
        paging: Paging,
    ) -> Result<Page<ClanRanking>> {
        let path = format!("locations/{location_id}/rankings/clans");
        fetch_page(&self.transport, &path, paging_params(&paging), "items").await
    }

    /// Player leaderboard for a location.
    ///
    /// Deprecated upstream: this endpoint now returns an empty list. Use
    /// [`Self::path_of_legend_players`] instead.
    ///
    /// # Errors
    ///
    /// Returns an error when the request or decoding fails.
    pub async fn player_rankings(
        &self,
        location_id: u64,
        paging: Paging,
    ) -> Result<Page<PlayerRanking>> {
        let path = format!("locations/{location_id}/rankings/players");
        fetch_page(&self.transport, &path, paging_params(&paging), "items").await
    }

    /// Clan war leaderboard for a location.
    ///
    /// # Errors
    ///
    /// Returns an error when the request or decoding fails.
    pub async fn clan_war_rankings(
        &self,
        location_id: u64,
        paging: Paging,
    ) -> Result<Page<ClanRanking>> {
        let path = format!("locations/{location_id}/rankings/clanwars");
        fetch_page(&self.transport, &path, paging_params(&paging), "items").await
    }

    /// Path of Legend player rankings for a location.
    ///
    /// # Errors
    ///
    /// Returns an error when the request or decoding fails.
    pub async fn path_of_legend_players(
        &self,
        location_id: u64,
        paging: Paging,
    ) -> Result<Page<PlayerPathOfLegendRanking>> {
        let path = format!("locations/{location_id}/pathoflegend/players");
        fetch_page(&self.transport, &path, paging_params(&paging), "items").await
    }

    /// Top Path of Legend players for a given season, globally.
    ///
    /// # Errors
    ///
    /// Returns an error when the request or decoding fails.
    pub async fn path_of_legend_season_rankings(
        &self,
        season_id: &str,
        paging: Paging,
    ) -> Result<Page<PlayerPathOfLegendRanking>> {
        validate_season(season_id)?;
        let path = format!("locations/global/pathoflegend/{season_id}/rankings/players");
        fetch_page(&self.transport, &path, paging_params(&paging), "items").await
    }

    /// List top-player league seasons.
    ///
    /// # Errors
    ///
    /// Returns an error when the request or decoding fails.
    pub async fn league_seasons(&self) -> Result<Vec<LeagueSeason>> {
        fetch_list(&self.transport, "locations/global/seasons", Vec::new()).await
    }

    /// List league seasons with unique ids and end times.
    ///
    /// # Errors
    ///
    /// Returns an error when the request or decoding fails.
    pub async fn league_seasons_v2(&self) -> Result<Vec<LeagueSeason>> {
        fetch_list(&self.transport, "locations/global/seasonsV2", Vec::new()).await
    }

    /// Get one league season by id.
    ///
    /// # Errors
    ///
    /// Returns an error when the request or decoding fails.
    pub async fn league_season(&self, season_id: &str) -> Result<LeagueSeason> {
        validate_season(season_id)?;
        fetch_model(
            &self.transport,
            &format!("locations/global/seasons/{season_id}"),
            Vec::new(),
        )
        .await
    }

    /// Top player rankings for a league season.
    ///
    /// Recent seasons may answer `404 Not Found`; historical seasons still
    /// return data. Prefer [`Self::path_of_legend_season_rankings`] for current
    /// competitive rankings.
    ///
    /// # Errors
    ///
    /// Returns an error when the request or decoding fails.
    pub async fn league_season_rankings(
        &self,
        season_id: &str,
        paging: Paging,
    ) -> Result<Page<PlayerRanking>> {
        validate_season(season_id)?;
        let path = format!("locations/global/seasons/{season_id}/rankings/players");
        fetch_page(&self.transport, &path, paging_params(&paging), "items").await
    }

    /// Rankings of a global tournament.
    ///
    /// # Errors
    ///
    /// Returns an error when the tag is invalid or the request fails.
    pub async fn global_tournament_rankings(
        &self,
        tournament_tag: impl AsRef<str>,
        paging: Paging,
    ) -> Result<Page<LadderTournamentRanking>> {
        let path = format!(
            "locations/global/rankings/tournaments/{}",
            tag_segment(tournament_tag)?
        );
        fetch_page(&self.transport, &path, paging_params(&paging), "items").await
    }
}
