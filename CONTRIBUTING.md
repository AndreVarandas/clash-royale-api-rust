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

This repository uses [Conventional Commits](https://www.conventionalcommits.org/).
Because merges are squashed, the PR title becomes the commit message, so it must
follow the same format:

- `feat: ...` for a new capability;
- `fix: ...` for a bug fix;
- `docs: ...`, `style: ...`, `refactor: ...`, `perf: ...`, `test: ...`,
  `build: ...`, `ci: ...`, `chore: ...`, `revert: ...` for everything else;
- `feat!: ...` or a `BREAKING CHANGE:` footer for a breaking change.

Keep the subject imperative and lower-case. `release-plz` uses these messages to
choose the next version and to write `CHANGELOG.md`.

For a security fix, follow [`SECURITY.md`](SECURITY.md) instead of opening a
public pull request with exploit details.

## Releases

Releases are automated with [release-plz](https://release-plz.dev):

1. Merge changes to `main` using a Conventional Commit PR title.
2. `release-plz` opens a `chore: release vX.Y.Z` PR with the version bump and
   changelog.
3. Review and merge that PR. `release-plz` publishes to crates.io, creates the
   `vX.Y.Z` tag and the GitHub release; docs.rs builds automatically.

Do not bump the version or edit `CHANGELOG.md` by hand. The workflow needs two
repository secrets:

- `CARGO_REGISTRY_TOKEN` — crates.io token with `publish-new` and
  `publish-update`;
- `RELEASE_PLZ_TOKEN` — fine-grained PAT with `Contents: Read and write` and
  `Pull requests: Read and write`. It lets the release PR trigger CI.

If you need to publish manually, bump the version, update the changelog, run the
local checks, then publish and tag:

```bash
cargo publish
git tag vX.Y.Z
git push origin vX.Y.Z
gh release create vX.Y.Z --generate-notes --title vX.Y.Z
```
