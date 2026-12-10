//! Card endpoints.

use std::sync::Arc;

use super::fetch_model;
use crate::error::Result;
use crate::models::CardList;
use crate::transport::Transport;

/// Every card in the game.
#[derive(Debug, Clone)]
pub struct Cards {
    pub(crate) transport: Arc<Transport>,
}

impl Cards {
    pub(crate) fn new(transport: Arc<Transport>) -> Self {
        Self { transport }
    }

    /// Every card in the game, including support cards, in one response.
    ///
    /// The `/cards` endpoint is not paginated: this is the only call you need.
    ///
    /// ```no_run
    /// # async fn example() -> clash_royale_api::Result<()> {
    /// # let api = clash_royale_api::Client::from_env()?;
    /// let cards = api.cards().all().await?;
    /// for card in cards.iter_all() {
    ///     println!("{}", card.name.as_ref().map(ToString::to_string).unwrap_or_default());
    /// }
    /// # Ok(())
    /// # }
    /// ```
    ///
    /// # Errors
    ///
    /// Returns an error when the request or decoding fails.
    pub async fn all(&self) -> Result<CardList> {
        fetch_model(&self.transport, "cards", Vec::new()).await
    }
}
