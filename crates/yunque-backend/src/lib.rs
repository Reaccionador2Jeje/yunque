//! YUNQUE Backend: an HTTP application runtime with a provider-friendly router.
//!
//! The same application router can be hosted by the built-in Tokio server or
//! embedded by an external runtime adapter. Embedding a router does not itself
//! provide scale-to-zero, scheduling, isolation or distributed autoscaling.

use axum::{routing::MethodRouter, Router};
use yunque_network::service::{development_router, NetworkMetrics};

/// An HTTP backend application that can be hosted directly or embedded.
#[derive(Clone, Default)]
pub struct BackendApp {
    routes: Router,
    metrics: NetworkMetrics,
}

impl BackendApp {
    /// Create an application with built-in health, WebSocket and metrics endpoints.
    pub fn new() -> Self {
        Self::default()
    }

    /// Register an HTTP route using Axum's route syntax.
    ///
    /// The built-in /health, /ws and /metrics paths are reserved.
    pub fn route(mut self, path: &'static str, methods: MethodRouter) -> Self {
        self.routes = self.routes.route(path, methods);
        self
    }

    /// Read a snapshot of requests processed by the built-in service layer.
    pub fn metrics(&self) -> yunque_network::service::MetricsSnapshot {
        self.metrics.snapshot()
    }

    /// Convert this application into an Axum router for an external host.
    ///
    /// The host remains responsible for scheduling, isolation, scaling and limits.
    pub fn into_router(self) -> Router {
        development_router(self.metrics).merge(self.routes)
    }
}

/// Re-export Axum so consumers can use the same router types as YUNQUE.
pub use axum;

#[cfg(test)]
mod tests {
    use super::*;
    use axum::{
        body::Body,
        http::{Request, StatusCode},
        routing::get,
    };
    use tower::ServiceExt;

    async fn hello() -> &'static str {
        "hello from yunque"
    }

    #[tokio::test]
    async fn app_serves_custom_routes_and_health() {
        let app = BackendApp::new().route("/hello", get(hello)).into_router();

        let response = app
            .clone()
            .oneshot(
                Request::builder()
                    .uri("/hello")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::OK);

        let health = app
            .oneshot(
                Request::builder()
                    .uri("/health")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(health.status(), StatusCode::OK);
    }
}
