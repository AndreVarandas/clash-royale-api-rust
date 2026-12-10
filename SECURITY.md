# Security policy

## Supported versions

| Version | Supported |
|---------|-----------|
| 0.1.x   | yes       |

## Reporting a vulnerability

Please **do not open a public issue** for a security problem.

Use the repository's **Security → Report a vulnerability** flow if private
vulnerability reporting is enabled. Otherwise, open a minimal public issue
asking for a private contact channel and do not include exploit details,
tokens, or personal data.

Include:

- the affected version and target platform;
- a minimal reproduction (a failing test is ideal);
- the impact you believe it has;
- any suggested fix, if you have one.

You can expect an acknowledgement within 7 days and a status update within 30
days. Please allow up to 90 days before public disclosure; we will credit you
unless you prefer otherwise.

## Threat model

This crate is a **client library**, not a server. It does not accept untrusted
network traffic. The main assets are:

1. the Clash Royale API token (IP-bound credential, shared by every request);
2. the integrity of the application that embeds the client.

The API itself is operated by Supercell. Vulnerabilities in the API, the game,
or the developer portal are out of scope and should be reported to Supercell.

## Security guarantees in this crate

- `#![forbid(unsafe_code)]` — the library contains no `unsafe` blocks.
- Tokens are never printed by `Debug`: `Client`, `ClientBuilder` and the
  transport redact them.
- Tokens are only read from an argument or `CLASH_ROYALE_API_TOKEN` /
  `CLASH_ROYALE_TOKEN_API`; no token is read from the command line in the CLI.
- `raw()` is GET-only and rejects absolute URLs, query strings, fragments,
  path traversal, backslashes and percent-encoded separators. Untrusted input
  cannot redirect the token to another host.
- Season ids are validated before they are interpolated into a path.
- The base URL must use HTTPS. Plain HTTP is accepted only for loopback test
  servers, and URLs containing credentials are rejected.
- Only `GET` requests are made, so automatic retries cannot repeat a
  non-idempotent operation.
- Request headers, tokens and environment maps are not logged. The optional
  `tracing` feature logs method, path, status, attempt and latency only.
- The default TLS backend is `rustls`; `native-tls` is opt-in.

## What application authors must do

- Keep the token server-side. Never ship it to a browser, mobile app, or
  client-side bundle.
- Do not log the token or the `Authorization` header. Prefer `Client::from_env`
  and a secret manager in production.
- Treat API responses as untrusted input: validate them before using them in
  HTML, SQL, shell commands, or file paths.
- Cache responses and rate-limit outbound calls. The official quota is low and
  retries do not create quota. Use a shared limiter when running more than one
  instance.
- Keep dependencies updated. CI runs `cargo audit` on every push and a weekly
  schedule.
- Pin the crate with a lockfile in applications; libraries should allow patch
  updates but review the changelog.

## Dependency policy

This crate keeps its dependency tree small: `reqwest`, `serde`, `serde_json`,
`thiserror`, `httpdate`, and `tokio` (time only). `clap` is optional and only
enabled by the `cli` feature. New dependencies must be justified by a concrete
capability, not convenience.

## Disclosure

Once a fix is available, we publish a patched release and, when the repository
is public, a GitHub security advisory. If you believe a release is affected,
upgrade to the latest 0.1.x.
