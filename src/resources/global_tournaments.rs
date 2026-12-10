//! Global tournament endpoints.

use std::sync::Arc;

use super::fetch_list;
use crate::error::Result;
use crate::models::LadderTournament;
use crate::transport::Transport;

/// The global tournaments anyone can join right now.
#[derive(Debug, Clone)]
pub struct GlobalTournaments {
    pub(crate) transport: Arc<Transport>,
}

impl GlobalTournaments {
    pub(crate) fn new(transport: Arc<Transport>) -> Self {
        Self { transport }
    }

    /// List all available global tournaments.
    ///
    /// # Errors
    ///
    /// Returns an error when the request or decoding fails.
    pub async fn list(&self) -> Result<Vec<LadderTournament>> {
        fetch_list(&self.transport, "globaltournaments", Vec::new()).await
    }
}
