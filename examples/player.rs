//! Fetch one player and print the profile as JSON.
//!
//! ```bash
//! export CLASH_ROYALE_API_TOKEN="your-token"
//! cargo run --example player -- '#LPP289'
//! ```

use clash_royale_api::Client;

#[tokio::main]
async fn main() -> clash_royale_api::Result<()> {
    let api = Client::from_env()?;
    let tag = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "#LPP289".to_owned());

    let player = api.players().get(&tag).await?;
    println!(
        "{}",
        serde_json::to_string_pretty(&player).expect("players are serializable")
    );
    Ok(())
}
