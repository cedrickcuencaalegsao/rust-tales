use std::time::Duration;

use rust_tales_server::{
    axum::{routing::get, Router},
    init_logging, Application, Config, Data, Result,
};

async fn hello() -> Data<&'static str> {
    Data {
        data: "Hello from Rust Tales",
    }
}

/// Used to check that in-flight requests finish during shutdown.
async fn slow() -> Data<&'static str> {
    tokio::time::sleep(Duration::from_secs(10)).await;
    Data { data: "done" }
}

fn main() -> Result<()> {
    // Composition root: wire adapters to application services here.
    let config = Config::load(concat!(env!("CARGO_MANIFEST_DIR"), "/config"))?;
    init_logging(&config.logging)?;

    let routes = Router::new()
        .route("/hello", get(hello))
        .route("/slow", get(slow));

    Application::new(&config.server).routes(routes).run()
}
