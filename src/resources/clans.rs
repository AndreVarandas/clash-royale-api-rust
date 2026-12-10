//! Clan endpoints.

use std::sync::Arc;

use super::{fetch_model, fetch_page, paging_params, push_param, tag_segment};
use crate::error::Result;
use crate::models::{
    Clan, ClanMember, ClanWarLogEntry, CurrentClanWar, CurrentRiverRace, RiverRaceLogEntry,
};
use crate::pagination::{Page, Paging};
use crate::transport::Transport;

/// Everything about clans.
#[derive(Debug, Clone)]
pub struct Clans {
    pub(crate) transport: Arc<Transport>,
}

impl Clans {
    pub(crate) fn new(transport: Arc<Transport>) -> Self {
        Self { transport }
    }

    /// Get a clan by tag.
    ///
    /// ```no_run
    /// # async fn example() -> clash_royale_api::Result<()> {
    /// # let api = clash_royale_api::Client::from_env()?;
    /// let clan = api.clans().get("2PP").await?;
    /// println!("{} ({:?} members)", clan.name.unwrap_or_default(), clan.members);
    /// # Ok(())
    /// # }
    /// ```
    ///
    /// # Errors
    ///
    /// Returns [`Error::InvalidTag`](crate::Error::InvalidTag) for impossible
    /// tags, and the usual API errors otherwise.
    pub async fn get(&self, tag: impl AsRef<str>) -> Result<Clan> {
        let path = format!("clans/{}", tag_segment(tag)?);
        fetch_model(&self.transport, &path, Vec::new()).await
    }

    /// Search clans by name and/or filters.
    ///
    /// `name` should be at least three characters. The result is a [`Page`];
    /// call `.all().await?` to collect every page.
    ///
    /// ```no_run
    /// # async fn example() -> clash_royale_api::Result<()> {
    /// # let api = clash_royale_api::Client::from_env()?;
    /// let search = clash_royale_api::ClanSearch::new()
    ///     .name("Royale")
    ///     .min_score(4000)
    ///     .limit(20);
    /// let page = api.clans().search(search).await?;
    /// for clan in &page.items {
    ///     println!("{}", clan.name.clone().unwrap_or_default());
    /// }
    /// # Ok(())
    /// # }
    /// ```
    ///
    /// # Errors
    ///
    /// Returns an error when the request or decoding fails.
    pub async fn search(&self, search: ClanSearch) -> Result<Page<Clan>> {
        let mut params = Vec::new();
        push_param(&mut params, "name", search.name);
        push_param(&mut params, "locationId", search.location_id);
        push_param(&mut params, "minMembers", search.min_members);
        push_param(&mut params, "maxMembers", search.max_members);
        push_param(&mut params, "minScore", search.min_score);
        params.extend(paging_params(&search.paging));
        fetch_page(&self.transport, "clans", params, "items").await
    }

    /// List a clan's members, as an iterable [`Page`].
    ///
    /// ```no_run
    /// # async fn example() -> clash_royale_api::Result<()> {
    /// # let api = clash_royale_api::Client::from_env()?;
    /// use clash_royale_api::Paging;
    /// let page = api.clans().members("2PP", Paging::new().limit(50)).await?;
    /// for member in &page.items {
    ///     println!("{}: {:?}", member.name.clone().unwrap_or_default(), member.trophies);
    /// }
    /// # Ok(())
    /// # }
    /// ```
    ///
    /// # Errors
    ///
    /// Returns an error when the tag is invalid or the request fails.
    pub async fn members(&self, tag: impl AsRef<str>, paging: Paging) -> Result<Page<ClanMember>> {
        let path = format!("clans/{}/members", tag_segment(tag)?);
        fetch_page(&self.transport, &path, paging_params(&paging), "items").await
    }

    /// The clan's classic war history, newest first.
    ///
    /// # Errors
    ///
    /// Returns an error when the tag is invalid or the request fails.
    pub async fn war_log(
        &self,
        tag: impl AsRef<str>,
        paging: Paging,
    ) -> Result<Page<ClanWarLogEntry>> {
        let path = format!("clans/{}/warlog", tag_segment(tag)?);
        fetch_page(&self.transport, &path, paging_params(&paging), "items").await
    }

    /// The clan's current classic war.
    ///
    /// Classic wars were retired upstream, so the API normally answers `410
    /// Gone`. Prefer [`Self::current_river_race`].
    ///
    /// # Errors
    ///
    /// Returns an error when the tag is invalid or the request fails.
    pub async fn current_war(&self, tag: impl AsRef<str>) -> Result<CurrentClanWar> {
        let path = format!("clans/{}/currentwar", tag_segment(tag)?);
        fetch_model(&self.transport, &path, Vec::new()).await
    }

    /// The clan's river-race (Clan Wars 2) history, week by week.
    ///
    /// # Errors
    ///
    /// Returns an error when the tag is invalid or the request fails.
    pub async fn river_race_log(
        &self,
        tag: impl AsRef<str>,
        paging: Paging,
    ) -> Result<Page<RiverRaceLogEntry>> {
        let path = format!("clans/{}/riverracelog", tag_segment(tag)?);
        fetch_page(&self.transport, &path, paging_params(&paging), "items").await
    }

    /// The clan's current river race.
    ///
    /// # Errors
    ///
    /// Returns an error when the tag is invalid or the request fails.
    pub async fn current_river_race(&self, tag: impl AsRef<str>) -> Result<CurrentRiverRace> {
        let path = format!("clans/{}/currentriverrace", tag_segment(tag)?);
        fetch_model(&self.transport, &path, Vec::new()).await
    }
}

/// Filters for [`Clans::search`].
///
/// ```
/// use clash_royale_api::ClanSearch;
///
/// let search = ClanSearch::new()
///     .name("Royale")
///     .min_members(10)
///     .min_score(4000)
///     .limit(25);
/// assert_eq!(search.name.as_deref(), Some("Royale"));
/// ```
#[derive(Debug, Clone, Default)]
pub struct ClanSearch {
    /// Clan name fragment (at least three characters).
    pub name: Option<String>,
    /// Location id to filter by.
    pub location_id: Option<u64>,
    /// Minimum number of members.
    pub min_members: Option<u32>,
    /// Maximum number of members.
    pub max_members: Option<u32>,
    /// Minimum clan score.
    pub min_score: Option<u32>,
    /// Pagination options.
    pub paging: Paging,
}

impl ClanSearch {
    /// An empty search.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Filter by clan name fragment.
    #[must_use]
    pub fn name(mut self, name: impl Into<String>) -> Self {
        self.name = Some(name.into());
        self
    }

    /// Filter by location id.
    #[must_use]
    pub fn location_id(mut self, location_id: u64) -> Self {
        self.location_id = Some(location_id);
        self
    }

    /// Filter by minimum member count.
    #[must_use]
    pub fn min_members(mut self, min_members: u32) -> Self {
        self.min_members = Some(min_members);
        self
    }

    /// Filter by maximum member count.
    #[must_use]
    pub fn max_members(mut self, max_members: u32) -> Self {
        self.max_members = Some(max_members);
        self
    }

    /// Filter by minimum clan score.
    #[must_use]
    pub fn min_score(mut self, min_score: u32) -> Self {
        self.min_score = Some(min_score);
        self
    }

    /// Set the page size.
    #[must_use]
    pub fn limit(mut self, limit: u32) -> Self {
        self.paging.limit = Some(limit);
        self
    }

    /// Ask for the page after this cursor.
    #[must_use]
    pub fn after(mut self, cursor: impl Into<String>) -> Self {
        self.paging.after = Some(cursor.into());
        self
    }

    /// Ask for the page before this cursor.
    #[must_use]
    pub fn before(mut self, cursor: impl Into<String>) -> Self {
        self.paging.before = Some(cursor.into());
        self
    }
}
