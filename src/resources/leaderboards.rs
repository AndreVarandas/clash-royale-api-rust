//! Trophy-road leaderboard endpoints.

use std::sync::Arc;

use super::{fetch_list, fetch_page, paging_params};
use crate::error::Result;
use crate::models::{Leaderboard, LeaderboardEntry};
use crate::pagination::{Page, Paging};
use crate::transport::Transport;

/// Trophy-road leaderboards.
#[derive(Debug, Clone)]
pub struct Leaderboards {
    pub(crate) transport: Arc<Transport>,
}

impl Leaderboards {
    pub(crate) fn new(transport: Arc<Transport>) -> Self {
        Self { transport }
    }

    /// List all leaderboards.
    ///
    /// # Errors
    ///
    /// Returns an error when the request or decoding fails.
    pub async fn list(&self) -> Result<Vec<Leaderboard>> {
        fetch_list(&self.transport, "leaderboards", Vec::new()).await
    }

    /// The players on one leaderboard.
    ///
    /// # Errors
    ///
    /// Returns an error when the request or decoding fails.
    pub async fn get(&self, leaderboard_id: u64, paging: Paging) -> Result<Page<LeaderboardEntry>> {
        let path = format!("leaderboard/{leaderboard_id}");
        fetch_page(&self.transport, &path, paging_params(&paging), "items").await
    }

    /// The players on one competitive league of a leaderboard.
    ///
    /// # Errors
    ///
    /// Returns an error when the request or decoding fails.
    pub async fn league(
        &self,
        leaderboard_id: u64,
        league_id: u64,
        paging: Paging,
    ) -> Result<Page<LeaderboardEntry>> {
        let path = format!("leaderboard/{leaderboard_id}/leagues/{league_id}");
        fetch_page(&self.transport, &path, paging_params(&paging), "items").await
    }
}
