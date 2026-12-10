//! Event endpoints.

use std::sync::Arc;

use super::fetch_list;
use crate::error::Result;
use crate::models::TrailEvent;
use crate::transport::Transport;

/// Current in-game events.
#[derive(Debug, Clone)]
pub struct Events {
    pub(crate) transport: Arc<Transport>,
}

impl Events {
    pub(crate) fn new(transport: Arc<Transport>) -> Self {
        Self { transport }
    }

    /// List ongoing events, with localized titles and descriptions.
    ///
    /// # Errors
    ///
    /// Returns an error when the request or decoding fails.
    pub async fn list(&self) -> Result<Vec<TrailEvent>> {
        fetch_list(&self.transport, "events", Vec::new()).await
    }
}
