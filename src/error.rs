//! Errors returned by the client.
//!
//! API failures keep the HTTP status, the API's machine-readable `reason`, the
//! parsed body, and a human/agent-friendly message with a suggested next step.

use std::fmt;

use reqwest::StatusCode;
use serde_json::Value;

/// A convenient alias for results from this crate.
pub type Result<T> = std::result::Result<T, Error>;

/// Every error this crate can return.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    /// No token was supplied and no token environment variable was set.
    #[error(
        "no API token was provided; pass one to Client::new or set the \
         CLASH_ROYALE_API_TOKEN environment variable (a free token is available at \
         https://developer.clashroyale.com/#/account)"
    )]
    MissingToken,

    /// A tag contains characters that cannot appear in a Clash Royale tag.
    #[error("invalid tag {tag:?}. {hint}")]
    InvalidTag {
        /// The tag exactly as the caller passed it.
        tag: String,
        /// What a valid tag looks like.
        hint: &'static str,
    },

    /// The API answered with an error status.
    #[error(transparent)]
    Api(#[from] ApiError),

    /// The request could not be sent or the connection failed.
    #[error(transparent)]
    Http(#[from] reqwest::Error),

    /// A successful response could not be decoded into the expected type.
    #[error("could not decode the response from `{endpoint}`: {source}")]
    Decode {
        /// The endpoint whose response failed to decode.
        endpoint: String,
        /// The underlying deserialization error.
        #[source]
        source: serde_json::Error,
    },

    /// The client was configured with an invalid base URL.
    #[error("invalid client configuration: {0}")]
    Config(String),
}

impl Error {
    /// The HTTP status associated with this error, when there is one.
    #[must_use]
    pub fn status(&self) -> Option<u16> {
        match self {
            Self::Api(error) => Some(error.status),
            Self::Http(error) => error.status().map(|status| status.as_u16()),
            _ => None,
        }
    }

    /// The API error, when this error came from an HTTP error response.
    #[must_use]
    pub fn api(&self) -> Option<&ApiError> {
        match self {
            Self::Api(error) => Some(error),
            _ => None,
        }
    }

    /// The classified API error kind, when this came from the API.
    #[must_use]
    pub fn kind(&self) -> Option<ApiErrorKind> {
        self.api().map(|error| error.kind)
    }

    /// Whether the API answered `404 Not Found` (or `410 Gone`).
    #[must_use]
    pub fn is_not_found(&self) -> bool {
        matches!(
            self.kind(),
            Some(ApiErrorKind::NotFound | ApiErrorKind::Gone)
        )
    }

    /// Whether the API throttled the request (`429`).
    #[must_use]
    pub fn is_rate_limited(&self) -> bool {
        matches!(self.kind(), Some(ApiErrorKind::RateLimit))
    }

    /// Whether the API rejected the token or this IP (`403`).
    #[must_use]
    pub fn is_authentication(&self) -> bool {
        matches!(self.kind(), Some(ApiErrorKind::Authentication))
    }

    /// Whether the API is temporarily down for maintenance (`503`).
    #[must_use]
    pub fn is_maintenance(&self) -> bool {
        matches!(self.kind(), Some(ApiErrorKind::Maintenance))
    }
}

/// A structured error returned by the Clash Royale API.
#[derive(Debug, Clone)]
pub struct ApiError {
    /// A coarse classification of the HTTP status.
    pub kind: ApiErrorKind,
    /// The HTTP status code.
    pub status: u16,
    /// The API's machine-readable `reason`, when present.
    pub reason: Option<String>,
    /// The parsed response body (or the raw text when it was not JSON).
    pub body: Value,
    /// A human/agent-friendly message, including a suggested next step.
    pub message: String,
}

impl ApiError {
    pub(crate) fn from_body(status: StatusCode, body: Value) -> Self {
        let kind = ApiErrorKind::from_status(status);
        let reason = body
            .get("reason")
            .and_then(Value::as_str)
            .map(ToOwned::to_owned);
        let detail = body
            .get("message")
            .and_then(Value::as_str)
            .or_else(|| body.as_str())
            .unwrap_or_default();

        let mut message = if detail.is_empty() {
            format!("The API answered HTTP {}.", status.as_u16())
        } else {
            detail.to_owned()
        };

        if let Some(hint) = hint_for(kind, &message) {
            if !message.is_empty() {
                message.push(' ');
            }
            message.push_str(hint);
        }

        Self {
            kind,
            status: status.as_u16(),
            reason,
            body,
            message,
        }
    }

    /// Whether this status is worth retrying.
    #[must_use]
    pub fn is_retryable(&self) -> bool {
        self.kind.is_retryable()
    }
}

impl fmt::Display for ApiError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.message)
    }
}

impl std::error::Error for ApiError {}

/// A coarse classification of an API error.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ApiErrorKind {
    /// `400 Bad Request`.
    BadRequest,
    /// `403 Forbidden` (bad token or IP not whitelisted).
    Authentication,
    /// `404 Not Found`.
    NotFound,
    /// `410 Gone` (an endpoint removed by Supercell).
    Gone,
    /// `429 Too Many Requests`.
    RateLimit,
    /// `503 Service Unavailable` (maintenance).
    Maintenance,
    /// Any other `5xx` response.
    Server,
    /// A status this crate does not classify.
    Unknown,
}

impl ApiErrorKind {
    fn from_status(status: StatusCode) -> Self {
        match status.as_u16() {
            400 => Self::BadRequest,
            403 => Self::Authentication,
            404 => Self::NotFound,
            410 => Self::Gone,
            429 => Self::RateLimit,
            503 => Self::Maintenance,
            500..=599 => Self::Server,
            _ => Self::Unknown,
        }
    }

    /// Whether retrying a request with this error kind can succeed.
    #[must_use]
    pub fn is_retryable(self) -> bool {
        matches!(self, Self::RateLimit | Self::Maintenance | Self::Server)
    }

    /// A short, stable name suitable for logs and agent output.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::BadRequest => "bad_request",
            Self::Authentication => "authentication",
            Self::NotFound => "not_found",
            Self::Gone => "gone",
            Self::RateLimit => "rate_limit",
            Self::Maintenance => "maintenance",
            Self::Server => "server",
            Self::Unknown => "unknown",
        }
    }
}

fn hint_for(kind: ApiErrorKind, detail: &str) -> Option<&'static str> {
    let lowered = detail.to_ascii_lowercase();
    let endpoint_is_down = ["temporarily disabled", "permanently removed", "maintenance"]
        .iter()
        .any(|phrase| lowered.contains(phrase));

    match kind {
        ApiErrorKind::BadRequest => Some(
            "Check the query parameters. Tags are normalized automatically, so the tag is rarely the culprit.",
        ),
        ApiErrorKind::Authentication => Some(
            "Check that the token is valid and that this machine's IP is whitelisted at developer.clashroyale.com/#/account, or use a proxy such as https://proxy.royaleapi.dev/v1.",
        ),
        ApiErrorKind::NotFound if !endpoint_is_down => {
            Some("Check the tag or id: the resource may not exist (yet).")
        }
        ApiErrorKind::Gone => Some(
            "This endpoint was permanently removed by Supercell; remove the call from the code.",
        ),
        ApiErrorKind::RateLimit => Some(
            "The client already retried for you; slow down or spread the work out.",
        ),
        ApiErrorKind::Maintenance => {
            Some("The API is temporarily down for maintenance; try again later.")
        }
        ApiErrorKind::Server => {
            Some("Something failed on the API side; the client already retried the request.")
        }
        ApiErrorKind::NotFound | ApiErrorKind::Unknown => None,
    }
}
