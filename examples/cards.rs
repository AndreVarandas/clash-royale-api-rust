//! Fetch every card and print it as JSON.
//!
//! ```bash
//! export CLASH_ROYALE_API_TOKEN="your-token"
//! cargo run --example cards
//! ```

use clash_royale_api::Client;

#[tokio::main]
async fn main() -> clash_royale_api::Result<()> {
    let api = Client::from_env()?;
    let cards = api.cards().all().await?;

    println!(
        "{}",
        serde_json::to_string_pretty(&cards).expect("cards are serializable")
    );
    Ok(())
}
