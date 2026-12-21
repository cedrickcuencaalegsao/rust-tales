//! Axum backend runtime for Rust Tales applications.

mod app;
mod response;

pub use app::{Application, Readiness, API_PREFIX};
pub use response::{ApiError, ApiResult, Data};

pub use axum;
pub use rust_tales_config::{Config, ServerConfig};
pub use rust_tales_core::{Error, Result};
pub use rust_tales_logging::init as init_logging;
