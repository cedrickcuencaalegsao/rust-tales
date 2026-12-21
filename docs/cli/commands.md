# CLI commands

## `rust-tales new <name>`
Creates an application folder with the hexagonal layers and `config/config.toml`.
It fails if the folder already exists.

## `rust-tales check [--config-dir <dir>]`
Loads and validates the configuration. The default folder is `config`.

While developing the framework, run commands through Cargo:

```bash
cargo run -p rust_tales_cli -- new my-app
```
