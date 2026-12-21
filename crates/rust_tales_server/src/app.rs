use std::{
    future::{Future, IntoFuture},
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc,
    },
    time::Duration,
};

use axum::{extract::Request, http::StatusCode, routing::get, Router};
use rust_tales_config::ServerConfig;
use rust_tales_core::{Error, Result};
use tokio::{net::TcpListener, sync::oneshot};
use tower::ServiceBuilder;
use tower_http::{
    request_id::{MakeRequestUuid, PropagateRequestIdLayer, SetRequestIdLayer},
    timeout::TimeoutLayer,
    trace::{DefaultOnResponse, TraceLayer},
};
use tracing::Level;

use crate::ApiError;

pub const API_PREFIX: &str = "/api/v1";

/// Shared readiness flag reported by `/ready`.
#[derive(Debug, Clone, Default)]
pub struct Readiness(Arc<AtomicBool>);

impl Readiness {
    pub fn is_ready(&self) -> bool {
        self.0.load(Ordering::SeqCst)
    }

    fn set(&self, ready: bool) {
        self.0.store(ready, Ordering::SeqCst);
    }
}

pub struct Application {
    config: ServerConfig,
    readiness: Readiness,
    api: Router,
}

impl Application {
    pub fn new(config: &ServerConfig) -> Self {
        Self {
            config: config.clone(),
            readiness: Readiness::default(),
            api: Router::new(),
        }
    }

    /// Adds a route group under `/api/v1`.
    pub fn routes(mut self, routes: Router) -> Self {
        self.api = self.api.merge(routes);
        self
    }

    pub fn readiness(&self) -> Readiness {
        self.readiness.clone()
    }

    /// Builds the router. Middleware runs top to bottom on the request.
    pub fn router(&self) -> Router {
        let readiness = self.readiness();
        let timeout = Duration::from_secs(self.config.request_timeout);

        let trace = TraceLayer::new_for_http()
            .make_span_with(|request: &Request| {
                let request_id = request
                    .headers()
                    .get("x-request-id")
                    .and_then(|value| value.to_str().ok())
                    .unwrap_or("-");
                tracing::info_span!(
                    "request",
                    method = %request.method(),
                    path = %request.uri().path(),
                    request_id = %request_id,
                )
            })
            .on_response(DefaultOnResponse::new().level(Level::INFO));

        let middleware = ServiceBuilder::new()
            .layer(SetRequestIdLayer::x_request_id(MakeRequestUuid))
            .layer(trace)
            .layer(PropagateRequestIdLayer::x_request_id())
            .layer(TimeoutLayer::with_status_code(
                StatusCode::REQUEST_TIMEOUT,
                timeout,
            ));

        Router::new()
            .route("/health", get(|| async { StatusCode::OK }))
            .route(
                "/ready",
                get(move || {
                    let readiness = readiness.clone();
                    async move {
                        if readiness.is_ready() {
                            StatusCode::OK
                        } else {
                            StatusCode::SERVICE_UNAVAILABLE
                        }
                    }
                }),
            )
            .nest(API_PREFIX, self.api.clone())
            .fallback(|| async { ApiError::not_found("route not found") })
            .layer(middleware)
    }

    /// Starts the Tokio runtime and serves until Ctrl+C or SIGTERM.
    pub fn run(self) -> Result<()> {
        let runtime = tokio::runtime::Builder::new_multi_thread()
            .worker_threads(self.config.workers)
            .enable_all()
            .build()
            .map_err(|e| Error::io("cannot start the runtime", e))?;

        runtime.block_on(async move {
            let host = self.config.host.clone();
            let port = self.config.port;
            let listener = TcpListener::bind((host.as_str(), port))
                .await
                .map_err(|e| Error::io(format!("cannot bind {host}:{port}"), e))?;
            tracing::info!(%host, port, "listening");
            self.serve(listener, shutdown_signal()).await
        })
    }

    /// Serves on `listener` until `signal` completes, then drains.
    pub async fn serve(
        self,
        listener: TcpListener,
        signal: impl Future<Output = ()>,
    ) -> Result<()> {
        let router = self.router();
        let delay = Duration::from_secs(self.config.shutdown_delay);
        let grace = Duration::from_secs(self.config.graceful_shutdown_timeout);
        let failed = |e| Error::io("server failed", e);

        let (stop_tx, stop_rx) = oneshot::channel::<()>();
        let server = axum::serve(listener, router)
            .with_graceful_shutdown(async move {
                let _ = stop_rx.await;
            })
            .into_future();
        let mut server = std::pin::pin!(server);

        self.readiness.set(true);
        tokio::select! {
            result = &mut server => return result.map_err(failed),
            () = signal => {}
        }

        self.readiness.set(false);
        tracing::info!("shutting down, no longer ready");
        tokio::select! {
            result = &mut server => return result.map_err(failed),
            () = tokio::time::sleep(delay) => {}
        }

        let _ = stop_tx.send(());
        match tokio::time::timeout(grace, &mut server).await {
            Ok(result) => result.map_err(failed),
            Err(_) => {
                tracing::warn!("grace period ended, dropping remaining requests");
                Ok(())
            }
        }
    }
}

async fn shutdown_signal() {
    let interrupt = async {
        if tokio::signal::ctrl_c().await.is_err() {
            std::future::pending::<()>().await;
        }
    };

    #[cfg(unix)]
    let terminate = async {
        use tokio::signal::unix::{signal, SignalKind};
        match signal(SignalKind::terminate()) {
            Ok(mut stream) => {
                stream.recv().await;
            }
            Err(_) => std::future::pending::<()>().await,
        }
    };
    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    tokio::select! {
        () = interrupt => {}
        () = terminate => {}
    }
}

#[cfg(test)]
mod tests {
    use axum::body::Body;
    use tower::ServiceExt;

    use super::*;

    async fn call(app: &Application, path: &str) -> axum::response::Response {
        let request = Request::builder().uri(path).body(Body::empty()).unwrap();
        app.router().oneshot(request).await.unwrap()
    }

    #[tokio::test]
    async fn readiness_follows_the_flag() {
        let app = Application::new(&ServerConfig::default());
        assert_eq!(call(&app, "/ready").await.status(), 503);
        app.readiness.set(true);
        assert_eq!(call(&app, "/ready").await.status(), 200);
    }

    #[tokio::test]
    async fn routes_are_grouped_and_get_a_request_id() {
        let app = Application::new(&ServerConfig::default())
            .routes(Router::new().route("/ping", get(|| async { "pong" })));
        let response = call(&app, "/api/v1/ping").await;
        assert_eq!(response.status(), 200);
        assert!(response.headers().contains_key("x-request-id"));
    }
}
