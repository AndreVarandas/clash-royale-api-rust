# Contributing

Thanks for improving the crate. Keep changes small, documented and covered by a
test.

## Before you start

- Rust 1.88 or newer (the MSRV is checked in CI).
- No API token is needed: tests use `wiremock` and a fake token.
- Read [`AGENTS.md`](AGENTS.md) if you are an AI agent; the endpoint map is in
  [`llms.txt`](llms.txt).

## Local checks

```bash
cargo fmt --all -- --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test --all-features
cargo check --no-default-features
RUSTDOCFLAGS="-D warnings" cargo doc --all-features --no-deps
```

Run the CLI against a mock server or the real API only with your own token:

```bash
cargo run --features cli --bin clash-royale -- catalog --json
cargo run --features cli --bin clash-royale -- doctor
```

## Live smoke test

`examples/live_check.rs` exercises every operation in the catalog against the
real API. It discovers tags and ids at runtime, checks that the typed models
decode, and distinguishes missing data from real failures:

```bash
export CLASH_ROYALE_API_TOKEN="your-token"
cargo run --example live_check
cargo run --example live_check -- --json
```

The token is never printed. Retired endpoints and resource-specific `404`s are
reported as `expected`; anything else fails and makes the command exit non-zero.

If the token is IP-bound to another network, run through the RoyaleAPI proxy:

```bash
export CLASH_ROYALE_API_BASE_URL="https://proxy.royaleapi.dev/v1"
cargo run --example live_check
```

`--base-url URL` overrides the environment variable.

## What a good change looks like

- Public items have rustdoc, including `# Errors` where the function returns a
  `Result`.
- A new endpoint gets a resource method, a model, a `catalog::Endpoint` entry,
  and a test in `tests/client.rs`.
- A behaviour change gets a test that fails before the change.
- Error messages stay actionable and never include the token.
- No new dependency unless the capability is worth the supply-chain cost.
- No `unsafe` code; the crate forbids it.

## Commits and pull requests

- One logical change per commit; a short imperative subject line.
- Describe the user-visible effect and the tests you ran.
- For a security fix, follow [`SECURITY.md`](SECURITY.md) instead of opening a
  public pull request with exploit details.

## Release checklist

1. Update `CHANGELOG.md` and the version in `Cargo.toml`.
2. Run the full local checks above.
3. `cargo package --list` and `cargo publish --dry-run`.
4. Add the crates.io token as the `CARGO_REGISTRY_TOKEN` repository secret.
5. Tag `vX.Y.Z` and push the tag; the `Release` workflow publishes to crates.io
   and creates the GitHub release. docs.rs builds with all features.
