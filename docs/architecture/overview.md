# Architecture overview (Phase 1)

## Crates
Crates are named `rust_tales_<area>`. Dependencies point one way:

- `rust_tales_core`: no internal dependencies
- `rust_tales_config`: core
- `rust_tales_logging`: core, config
- `rust_tales_cli`: core, config, logging
- `rust_tales_server`: core, config, logging

## Server behavior
Middleware order: request ID, tracing, request ID propagation, timeout, handler.

On Ctrl+C or SIGTERM, `/ready` returns 503 while requests are still served for
`shutdown_delay` seconds. The server then stops accepting connections and waits up to
`graceful_shutdown_timeout` seconds. Requests still running after that are dropped.

## Hexagonal rules for applications
- `domain` depends on no other layer and no framework.
- `application` depends on `domain` and `ports`.
- `ports` define interfaces and may use `domain` types.
- `adapters` implement ports. Only adapters touch Axum, SQLx, Redis or Tonic.
- The composition root (`main.rs`) wires adapters to ports.

These rules are documented only; automated boundary tests come in Phase 11.

## Configuration
`config/config.toml`, overridden by `config/local.toml`. Unknown keys are errors,
so new sections are added to the typed `Config` as each phase needs them.
