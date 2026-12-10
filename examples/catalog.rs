//! Print the machine-readable catalog of every supported operation.
//!
//! This example needs no token and no network access.
//!
//! ```bash
//! cargo run --example catalog
//! ```

fn main() {
    for endpoint in clash_royale_api::catalog::endpoints() {
        println!(
            "{:<22} {:<28} -> {:<30} {}",
            format!("{}.{}", endpoint.resource, endpoint.method),
            endpoint.path,
            endpoint.returns,
            endpoint.summary
        );
        println!("  {}", endpoint.usage);
    }
}
