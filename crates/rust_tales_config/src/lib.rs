//! Typed TOML configuration: `config.toml`, optionally overridden by `local.toml`.

use std::{fs, net::IpAddr, path::Path};

use rust_tales_core::{Error, Result};
use serde::Deserialize;
use toml::{Table, Value};

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Config {
    pub app: AppConfig,
    pub server: ServerConfig,
    pub logging: LoggingConfig,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct AppConfig {
    pub name: String,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            name: "rust-tales-app".into(),
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct ServerConfig {
    pub host: String,
    pub port: u16,
    pub workers: usize,
    /// Seconds.
    pub request_timeout: u64,
    /// Seconds.
    pub graceful_shutdown_timeout: u64,
    /// Seconds to keep serving after `/ready` starts failing.
    pub shutdown_delay: u64,
}

impl Default for ServerConfig {
    fn default() -> Self {
        Self {
            host: "127.0.0.1".into(),
            port: 8080,
            workers: 4,
            request_timeout: 30,
            graceful_shutdown_timeout: 30,
            shutdown_delay: 0,
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct LoggingConfig {
    pub level: String,
    pub format: LogFormat,
}

impl Default for LoggingConfig {
    fn default() -> Self {
        Self {
            level: "info".into(),
            format: LogFormat::Pretty,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum LogFormat {
    Pretty,
    Json,
}

impl Config {
    /// Loads `<dir>/config.toml`, applies `<dir>/local.toml` if present, then validates.
    pub fn load(dir: impl AsRef<Path>) -> Result<Self> {
        let dir = dir.as_ref();
        let mut table = read_table(&dir.join("config.toml"))?;

        let local = dir.join("local.toml");
        if local.exists() {
            merge(&mut table, read_table(&local)?);
        }

        let config: Self = Value::Table(table)
            .try_into()
            .map_err(|e| Error::Config(e.to_string()))?;
        config.validate()?;
        Ok(config)
    }

    pub fn validate(&self) -> Result<()> {
        let fail = |message: &str| Err(Error::Validation(message.into()));

        if self.app.name.trim().is_empty() {
            return fail("app.name must not be empty");
        }
        if self.server.host.parse::<IpAddr>().is_err() {
            return fail("server.host must be an IP address");
        }
        if self.server.port == 0 {
            return fail("server.port must not be 0");
        }
        if self.server.workers == 0 {
            return fail("server.workers must be at least 1");
        }
        if self.server.request_timeout == 0 || self.server.graceful_shutdown_timeout == 0 {
            return fail("server timeouts must be at least 1 second");
        }
        if !["trace", "debug", "info", "warn", "error"].contains(&self.logging.level.as_str()) {
            return fail("logging.level must be trace, debug, info, warn, or error");
        }
        Ok(())
    }
}

fn read_table(path: &Path) -> Result<Table> {
    let text = fs::read_to_string(path)
        .map_err(|e| Error::io(format!("cannot read {}", path.display()), e))?;
    text.parse::<Table>()
        .map_err(|e| Error::Config(format!("{}: {e}", path.display())))
}

fn merge(base: &mut Table, overlay: Table) {
    for (key, value) in overlay {
        match (base.get_mut(&key), value) {
            (Some(Value::Table(base_table)), Value::Table(overlay_table)) => {
                merge(base_table, overlay_table);
            }
            (_, value) => {
                base.insert(key, value);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_are_valid() {
        assert!(Config::default().validate().is_ok());
    }

    #[test]
    fn zero_workers_is_rejected() {
        let mut config = Config::default();
        config.server.workers = 0;
        assert!(config.validate().is_err());
    }

    #[test]
    fn overlay_keeps_unrelated_keys() {
        let mut base: Table = "[server]\nport = 1\nworkers = 2".parse().unwrap();
        merge(&mut base, "[server]\nport = 3".parse().unwrap());
        assert_eq!(base["server"]["port"].as_integer(), Some(3));
        assert_eq!(base["server"]["workers"].as_integer(), Some(2));
    }
}
