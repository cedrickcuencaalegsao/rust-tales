# Changelog

## [Unreleased]

### Added
- Cargo workspace with `core`, `config`, `logging` and `cli` crates.
- TOML configuration with defaults, validation and `local.toml` overrides.
- Structured logging with `tracing`.
- `rust-tales new` and `rust-tales check` commands.
- CI workflow for formatting, linting and tests.
- `rust_tales_server` crate: Axum runtime with route groups under `/api/v1`.
- Request ID, tracing and timeout middleware.
- `/health` and `/ready` endpoints.
- Graceful shutdown with the `server.shutdown_delay` setting.
- JSON success and error response types.
- `hello_world` example application.

### Changed
- `rust-tales new` now generates an application that starts an Axum server.
