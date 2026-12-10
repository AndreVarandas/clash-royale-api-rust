//! A minimal axum service that exposes one player endpoint.
//!
//! This is the recommended production shape: build one [`Client`] at startup,
//! clone it into the router state, and keep the token on the server. Clones
//! share the connection pool and retry configuration.
//!
//! ```bash
//! export CLASH_ROYALE_API_TOKEN="your-token"
//! cargo run --example axum
//! curl http://127.0.0.1:3000/players/%23LPP289
//! ```
//!
//! The example deliberately does not cache. A real portal should cache
//! responses (the API quota is low) and, when running more than one instance,
//! use a shared rate limiter. See the "Using it from a web service" section of
//! the README.

use std::net::SocketAddr;

use axum::{
    extract::{Path, State},
    http::StatusCode,
    routing::get,
    Json, Router,
};
use clash_royale_api::{Client, Error, Player};

#[derive(Clone)]
struct AppState {
    api: Client,
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let state = AppState {
        api: Client::from_env()?,
    };

    let app = Router::new()
        .route("/health", get(|| async { "ok" }))
        .route("/players/{tag}", get(player_by_tag))
        .with_state(state);

    let addr = SocketAddr::from(([127, 0, 0, 1], 3000));
    let listener = tokio::net::TcpListener::bind(addr).await?;
    println!("listening on http://{addr}");
    axum::serve(listener, app).await?;
    Ok(())
}

/// `GET /players/{tag}` — tags are normalized by the client, so both
/// `%23LPP289` and `LPP289` work.
async fn player_by_tag(
    State(state): State<AppState>,
    Path(tag): Path<String>,
) -> Result<Json<Player>, (StatusCode, Json<ErrorBody>)> {
    state
        .api
        .players()
        .get(&tag)
        .await
        .map(Json)
        .map_err(error_response)
}

#[derive(serde::Serialize)]
struct ErrorBody {
    error: String,
}

/// Map library errors to useful HTTP status codes without leaking internals.
fn error_response(error: Error) -> (StatusCode, Json<ErrorBody>) {
    let status = match &error {
        Error::InvalidTag { .. } => StatusCode::BAD_REQUEST,
        Error::MissingToken | Error::Config(_) => StatusCode::INTERNAL_SERVER_ERROR,
        Error::Api(_) if error.is_not_found() => StatusCode::NOT_FOUND,
        Error::Api(_) if error.is_rate_limited() => StatusCode::TOO_MANY_REQUESTS,
        Error::Api(_) | Error::Http(_) | Error::Decode { .. } => StatusCode::BAD_GATEWAY,
    };

    (
        status,
        Json(ErrorBody {
            error: error.to_string(),
        }),
    )
}
