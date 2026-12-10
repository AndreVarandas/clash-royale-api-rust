//! Tournament endpoints.

use std::sync::Arc;

use super::{fetch_model, fetch_page, paging_params, push_param, tag_segment};
use crate::error::Result;
use crate::models::{Tournament, TournamentHeader};
use crate::pagination::{Page, Paging};
use crate::transport::Transport;

/// Tournaments you can search for and inspect.
#[derive(Debug, Clone)]
pub struct Tournaments {
    pub(crate) transport: Arc<Transport>,
}

impl Tournaments {
    pub(crate) fn new(transport: Arc<Transport>) -> Self {
        Self { transport }
    }

    /// Search tournaments by name (at least three characters).
    ///
    /// ```no_run
    /// # async fn example() -> clash_royale_api::Result<()> {
    /// # let api = clash_royale_api::Client::from_env()?;
    /// let tournaments = api
    ///     .tournaments()
    ///     .search(clash_royale_api::TournamentSearch::new().name("Royale"))
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    ///
    /// # Errors
    ///
    /// Returns an error when the request or decoding fails.
    pub async fn search(&self, search: TournamentSearch) -> Result<Page<TournamentHeader>> {
        let mut params = Vec::new();
        push_param(&mut params, "name", search.name);
        params.extend(paging_params(&search.paging));
        fetch_page(&self.transport, "tournaments", params, "items").await
    }

    /// Get one tournament by its tag.
    ///
    /// # Errors
    ///
    /// Returns an error when the tag is invalid or the request fails.
    pub async fn get(&self, tag: impl AsRef<str>) -> Result<Tournament> {
        let path = format!("tournaments/{}", tag_segment(tag)?);
        fetch_model(&self.transport, &path, Vec::new()).await
    }
}

/// Filters for [`Tournaments::search`].
#[derive(Debug, Clone, Default)]
pub struct TournamentSearch {
    /// Tournament name fragment (at least three characters).
    pub name: Option<String>,
    /// Pagination options.
    pub paging: Paging,
}

impl TournamentSearch {
    /// An empty search.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Filter by tournament name fragment.
    #[must_use]
    pub fn name(mut self, name: impl Into<String>) -> Self {
        self.name = Some(name.into());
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
