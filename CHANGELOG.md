# Changelog

All notable changes to this project are documented here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and the project uses
[Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.1.0] - 2026-12-10

### Added

- Async `Client` with resource accessors for players, clans, cards, events,
  tournaments, global tournaments, locations, leaderboards and raw GET calls.
- Typed models for the complete official GET surface, all `Serialize` +
  `Deserialize`, with unknown fields preserved in `extra`.
- `Tag` normalization (`2PP`, `#2PP`, `%232PP`, lowercase, whitespace).
- `Paging` and `Page<T>` with `next_page()`, `all()` and cursor access.
  `Page<T>` serializes as the original API response, so `Json(page)` works in
  web handlers.
- Structured errors with `kind`, `status`, `reason`, `body` and actionable hints.
- Automatic retries for `429` and `5xx`, honouring `Retry-After` with a cap.
- Machine-readable [`catalog`] of every operation, plus `llms.txt` and
  `AGENTS.md` for AI agents.
- Optional `cli` feature with the `clash-royale` binary: JSON/JSONL output,
  stable exit codes and JSON errors on stderr.
- Optional `tracing` feature with per-request debug events.
- `rustls-tls` (default) and `native-tls` backends.
- axum example showing the recommended web-service shape.

### Security

- Token redacted from all `Debug` output.
- `raw()` rejects absolute URLs, queries, fragments and path traversal.
- Base URLs must use HTTPS except for loopback test servers; credentials in
  URLs are rejected.
- `Page::all()` stops when the API repeats a cursor.
- `#![forbid(unsafe_code)]`.

[`catalog`]: https://docs.rs/clash-royale-api-rust/latest/clash_royale_api/catalog/
[Unreleased]: https://github.com/AndreVarandas/clash-royale-api-rust/compare/v0.1.0...HEAD
[0.1.0]: https://github.com/AndreVarandas/clash-royale-api-rust/releases/tag/v0.1.0
