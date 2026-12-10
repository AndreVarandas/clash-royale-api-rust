//! Client construction and the grouped resource accessors.

use std::env;
use std::sync::Arc;
use std::time::Duration;

use reqwest::{Client as HttpClient, Url};

use crate::catalog::Endpoint;
use crate::error::{Error, Result};
use crate::resources::{
    Cards, Clans, Events, GlobalTournaments, Leaderboards, Locations, Players, Raw, Tournaments,
};
use crate::transport::{
    SharedTransport, Transport, DEFAULT_BASE_URL, DEFAULT_MAX_RETRIES, DEFAULT_MAX_RETRY_DELAY,
    DEFAULT_RETRY_BACKOFF, DEFAULT_TIMEOUT,
};

/// Environment variables checked, in order, when no token is passed explicitly.
pub const TOKEN_ENV_VARS: [&str; 2] = ["CLASH_ROYALE_API_TOKEN", "CLASH_ROYALE_TOKEN_API"];

/// The entry point to the Clash Royale API.
///
/// A `Client` is cheap to clone: clones share one connection pool, token and
/// retry configuration.
///
/// ```no_run
/// use clash_royale_api::Client;
///
/// # async fn example() -> clash_royale_api::Result<()> {
/// let api = Client::from_env()?;
/// let cards = api.cards().all().await?;
/// # Ok(())
/// # }
/// ```
#[derive(Debug, Clone)]
pub struct Client {
    transport: SharedTransport,
}

impl Client {
    /// Create a client from an explicit token.
    ///
    /// # Errors
    ///
    /// Returns an error when the default base URL or HTTP client cannot be
    /// built.
    pub fn new(token: impl Into<String>) -> Result<Self> {
        Self::builder().token(token).build()
    }

    /// Create a client using `CLASH_ROYALE_API_TOKEN` (or
    /// `CLASH_ROYALE_TOKEN_API`).
    ///
    /// # Errors
    ///
    /// Returns [`Error::MissingToken`] when neither variable is set, or an
    /// error when the default HTTP client cannot be built.
    pub fn from_env() -> Result<Self> {
        Self::builder().build()
    }

    /// Start configuring a client.
    #[must_use]
    pub fn builder() -> ClientBuilder {
        ClientBuilder::default()
    }

    /// Every operation this crate supports, with usage examples.
    ///
    /// This is the quickest way for an AI agent to discover the API.
    #[must_use]
    pub fn catalog(&self) -> &'static [Endpoint] {
        crate::catalog::endpoints()
    }

    /// Player profiles, chests, and battle logs.
    #[must_use]
    pub fn players(&self) -> Players {
        Players::new(self.transport.clone())
    }

    /// Clans, members, wars, and river races.
    #[must_use]
    pub fn clans(&self) -> Clans {
        Clans::new(self.transport.clone())
    }

    /// Every card in the game.
    #[must_use]
    pub fn cards(&self) -> Cards {
        Cards::new(self.transport.clone())
    }

    /// Current in-game events.
    #[must_use]
    pub fn events(&self) -> Events {
        Events::new(self.transport.clone())
    }

    /// Searchable tournaments.
    #[must_use]
    pub fn tournaments(&self) -> Tournaments {
        Tournaments::new(self.transport.clone())
    }

    /// Global ladder tournaments.
    #[must_use]
    pub fn global_tournaments(&self) -> GlobalTournaments {
        GlobalTournaments::new(self.transport.clone())
    }

    /// Locations and their leaderboards.
    #[must_use]
    pub fn locations(&self) -> Locations {
        Locations::new(self.transport.clone())
    }

    /// Trophy-road leaderboards.
    #[must_use]
    pub fn leaderboards(&self) -> Leaderboards {
        Leaderboards::new(self.transport.clone())
    }

    /// Escape hatch for endpoints this crate does not wrap.
    #[must_use]
    pub fn raw(&self) -> Raw {
        Raw::new(self.transport.clone())
    }
}

/// Builder for [`Client`].
///
/// ```no_run
/// use std::time::Duration;
/// use clash_royale_api::Client;
///
/// # fn example() -> Result<(), clash_royale_api::Error> {
/// let api = Client::builder()
///     .token("my-token")
///     .timeout(Duration::from_secs(15))
///     .max_retries(5)
///     .build()?;
/// # Ok(())
/// # }
/// ```
#[derive(Clone)]
pub struct ClientBuilder {
    token: Option<String>,
    base_url: String,
    timeout: Duration,
    max_retries: u32,
    retry_backoff: Duration,
    max_retry_delay: Duration,
    http_client: Option<HttpClient>,
}

impl std::fmt::Debug for ClientBuilder {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ClientBuilder")
            .field("token", &self.token.as_ref().map(|_| "<redacted>"))
            .field("base_url", &self.base_url)
            .field("timeout", &self.timeout)
            .field("max_retries", &self.max_retries)
            .field("retry_backoff", &self.retry_backoff)
            .field("max_retry_delay", &self.max_retry_delay)
            .field("http_client", &self.http_client.is_some())
            .finish_non_exhaustive()
    }
}

impl Default for ClientBuilder {
    fn default() -> Self {
        Self {
            token: None,
            base_url: DEFAULT_BASE_URL.to_owned(),
            timeout: DEFAULT_TIMEOUT,
            max_retries: DEFAULT_MAX_RETRIES,
            retry_backoff: DEFAULT_RETRY_BACKOFF,
            max_retry_delay: DEFAULT_MAX_RETRY_DELAY,
            http_client: None,
        }
    }
}

impl ClientBuilder {
    /// Set the API token explicitly.
    #[must_use]
    pub fn token(mut self, token: impl Into<String>) -> Self {
        self.token = Some(token.into());
        self
    }

    /// Override the API root, for a proxy or a test server.
    ///
    /// The URL must use HTTPS. Plain HTTP is accepted only for loopback test
    /// servers, and URLs containing credentials are rejected.
    #[must_use]
    pub fn base_url(mut self, base_url: impl Into<String>) -> Self {
        self.base_url = base_url.into();
        self
    }

    /// Set the request timeout.
    #[must_use]
    pub fn timeout(mut self, timeout: Duration) -> Self {
        self.timeout = timeout;
        self
    }

    /// Set how many times throttled or failing requests are retried.
    #[must_use]
    pub fn max_retries(mut self, max_retries: u32) -> Self {
        self.max_retries = max_retries;
        self
    }

    /// Set the base delay for exponential backoff.
    #[must_use]
    pub fn retry_backoff(mut self, retry_backoff: Duration) -> Self {
        self.retry_backoff = retry_backoff;
        self
    }

    /// Cap any single retry wait, including a server-provided `Retry-After`.
    #[must_use]
    pub fn max_retry_delay(mut self, max_retry_delay: Duration) -> Self {
        self.max_retry_delay = max_retry_delay;
        self
    }

    /// Bring your own `reqwest::Client`.
    ///
    /// Its settings win, including timeout and default headers. When set, the
    /// token is optional: useful for a proxy that authenticates on your behalf.
    #[must_use]
    pub fn http_client(mut self, http_client: HttpClient) -> Self {
        self.http_client = Some(http_client);
        self
    }

    /// Build the client.
    ///
    /// # Errors
    ///
    /// Returns [`Error::MissingToken`] when no token is set and no token
    /// environment variable is present. Returns [`Error::Config`] for an
    /// invalid, insecure, or credentialed base URL.
    pub fn build(self) -> Result<Client> {
        // A caller-provided HTTP client stays theirs: do not inject an
        // environment token that its owner did not ask for.
        let explicit_token = self.token.and_then(normalize_token);
        let token = match &self.http_client {
            Some(_) => explicit_token,
            None => explicit_token.or_else(token_from_env),
        };

        if self.http_client.is_none() && token.is_none() {
            return Err(Error::MissingToken);
        }

        let mut base_url = Url::parse(&self.base_url).map_err(|error| {
            Error::Config(format!("invalid base URL {:?}: {error}", self.base_url))
        })?;
        if base_url.query().is_some() || base_url.fragment().is_some() {
            return Err(Error::Config(
                "the base URL must not contain a query string or fragment".to_owned(),
            ));
        }
        if !matches!(base_url.scheme(), "https" | "http") {
            return Err(Error::Config(format!(
                "the base URL must use http or https, got {:?}",
                base_url.scheme()
            )));
        }
        if base_url.scheme() == "http" && !is_loopback(&base_url) {
            return Err(Error::Config(
                "the base URL must use https; plain http is only allowed for loopback \
                 test servers"
                    .to_owned(),
            ));
        }
        if !base_url.username().is_empty() || base_url.password().is_some() {
            return Err(Error::Config(
                "the base URL must not contain credentials; pass the token to \
                 ClientBuilder::token"
                    .to_owned(),
            ));
        }
        if !base_url.path().ends_with('/') {
            base_url.set_path(&format!("{}/", base_url.path()));
        }

        let http = match self.http_client {
            Some(http) => http,
            None => HttpClient::builder()
                .timeout(self.timeout)
                .user_agent(concat!("clash-royale-api-rust/", env!("CARGO_PKG_VERSION")))
                .build()?,
        };

        let transport = Transport::new(
            http,
            base_url,
            token,
            self.max_retries,
            self.retry_backoff,
            self.max_retry_delay,
        );

        Ok(Client {
            transport: Arc::new(transport),
        })
    }
}

fn normalize_token(token: impl Into<String>) -> Option<String> {
    let token = token.into();
    let token = token.trim();
    (!token.is_empty()).then(|| token.to_owned())
}

fn is_loopback(url: &Url) -> bool {
    match url.host_str() {
        Some(host) => {
            let host = host
                .strip_prefix('[')
                .and_then(|host| host.strip_suffix(']'))
                .unwrap_or(host);
            host.eq_ignore_ascii_case("localhost")
                || host
                    .parse::<std::net::IpAddr>()
                    .is_ok_and(|ip| ip.is_loopback())
        }
        None => false,
    }
}

fn token_from_env() -> Option<String> {
    TOKEN_ENV_VARS
        .iter()
        .find_map(|name| env::var(name).ok().and_then(normalize_token))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn client_can_be_shared_as_web_application_state() {
        fn assert_send_sync_clone<T: Send + Sync + Clone + 'static>() {}
        assert_send_sync_clone::<Client>();
    }

    #[test]
    fn debug_never_prints_the_token() {
        let client = Client::builder()
            .token("super-secret-token")
            .build()
            .unwrap();
        assert!(!format!("{client:?}").contains("super-secret-token"));

        let builder = Client::builder().token("super-secret-token");
        assert!(!format!("{builder:?}").contains("super-secret-token"));
    }

    #[test]
    fn tokens_are_trimmed_and_empty_tokens_are_ignored() {
        assert_eq!(normalize_token("  abc  "), Some("abc".to_owned()));
        assert_eq!(normalize_token("   "), None);
        assert_eq!(normalize_token(""), None);
    }

    #[test]
    fn rejects_insecure_or_credentialed_base_urls() {
        for base_url in [
            "http://api.example.com/v1",
            "file:///tmp/api",
            "https://user:pass@api.example.com/v1",
            "wss://api.example.com/v1",
        ] {
            let result = Client::builder()
                .token("test-token")
                .base_url(base_url)
                .build();
            assert!(
                matches!(result, Err(Error::Config(_))),
                "{base_url:?} should be rejected"
            );
        }
    }

    #[test]
    fn accepts_https_and_loopback_http() {
        for base_url in [
            "https://api.example.com/v1",
            "http://127.0.0.1:8080",
            "http://localhost:8080/v1",
            "http://[::1]:8080",
        ] {
            Client::builder()
                .token("test-token")
                .base_url(base_url)
                .build()
                .unwrap_or_else(|error| panic!("{base_url:?} should be accepted: {error}"));
        }
    }
}
