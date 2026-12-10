//! Escape hatch for endpoints this crate does not wrap yet.

use std::sync::Arc;

use serde_json::Value;

use crate::error::Result;
use crate::transport::Transport;

/// Call any endpoint directly.
///
/// This is a **GET-only** escape hatch. The path must be relative to the
/// configured API root: absolute URLs, `..` traversal, query strings and
/// fragments are rejected, so untrusted input cannot redirect the token to
/// another host. The restricted `POST /players/{tag}/verifytoken` endpoint is
/// not supported.
///
/// ```no_run
/// # async fn example() -> clash_royale_api::Result<()> {
/// # let api = clash_royale_api::Client::from_env()?;
/// let body = api.raw().get("/players/%232PP").await?;
/// # Ok(())
/// # }
/// ```
#[derive(Debug, Clone)]
pub struct Raw {
    pub(crate) transport: Arc<Transport>,
}

impl Raw {
    pub(crate) fn new(transport: Arc<Transport>) -> Self {
        Self { transport }
    }

    /// GET a path relative to the base URL and return the parsed JSON.
    ///
    /// # Errors
    ///
    /// Returns an error when the request or decoding fails.
    pub async fn get(&self, path: &str) -> Result<Value> {
        self.transport.get_json(path, &[]).await
    }

    /// GET a path with query parameters and return the parsed JSON.
    ///
    /// # Errors
    ///
    /// Returns an error when the request or decoding fails.
    pub async fn get_with(&self, path: &str, params: &[(&str, &str)]) -> Result<Value> {
        let params = params
            .iter()
            .map(|(key, value)| ((*key).to_owned(), (*value).to_owned()))
            .collect::<Vec<_>>();
        self.transport.get_json(path, &params).await
    }
}
