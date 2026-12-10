//! Player endpoints.

use std::sync::Arc;

use super::{fetch_list, fetch_model, tag_segment};
use crate::error::Result;
use crate::models::{Battle, Player, UpcomingChests};
use crate::transport::Transport;

/// Everything about players.
#[derive(Debug, Clone)]
pub struct Players {
    pub(crate) transport: Arc<Transport>,
}

impl Players {
    pub(crate) fn new(transport: Arc<Transport>) -> Self {
        Self { transport }
    }

    /// Get a player profile by tag.
    ///
    /// The tag may be `#LPP289`, `LPP289`, `%23LPP289` or lowercase.
    ///
    /// ```no_run
    /// # async fn example() -> clash_royale_api::Result<()> {
    /// # let api = clash_royale_api::Client::from_env()?;
    /// let player = api.players().get("#LPP289").await?;
    /// println!("{}: {:?} trophies", player.name.unwrap_or_default(), player.trophies);
    /// # Ok(())
    /// # }
    /// ```
    ///
    /// # Errors
    ///
    /// Returns [`Error::InvalidTag`](crate::Error::InvalidTag) before making a
    /// request when the tag cannot be valid, and the usual API errors otherwise.
    pub async fn get(&self, tag: impl AsRef<str>) -> Result<Player> {
        let path = format!("players/{}", tag_segment(tag)?);
        fetch_model(&self.transport, &path, Vec::new()).await
    }

    /// The chests the player will receive next, in order.
    ///
    /// # Errors
    ///
    /// Returns an error when the tag is invalid or the request fails.
    pub async fn upcoming_chests(&self, tag: impl AsRef<str>) -> Result<UpcomingChests> {
        let path = format!("players/{}/upcomingchests", tag_segment(tag)?);
        fetch_model(&self.transport, &path, Vec::new()).await
    }

    /// The player's recent battles, newest first.
    ///
    /// # Errors
    ///
    /// Returns an error when the tag is invalid or the request fails.
    pub async fn battle_log(&self, tag: impl AsRef<str>) -> Result<Vec<Battle>> {
        let path = format!("players/{}/battlelog", tag_segment(tag)?);
        fetch_list(&self.transport, &path, Vec::new()).await
    }
}
