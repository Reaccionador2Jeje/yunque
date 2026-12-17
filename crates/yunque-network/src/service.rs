//! HTTP server, WebSocket endpoint and request metrics.

use std::{
    future::Future,
    net::SocketAddr,
    sync::{
        atomic::{AtomicU64, Ordering},
        Arc,
    },
};

use axum::{
    body::Body,
    extract::{
        ws::{Message, WebSocket, WebSocketUpgrade},
        State,
    },
    middleware::{self, Next},
    response::{IntoResponse, Response},
    routing::get,
    Router,
};
use tokio::net::{TcpListener, ToSocketAddrs};

use crate::Result;

/// A small snapshot of HTTP requests observed by a YUNQUE service.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct MetricsSnapshot {
    /// Total requests processed by the service.
    pub requests_total: u64,
    /// Requests that completed with a 5xx response.
    pub server_errors_total: u64,
}

/// Thread-safe request counters that can be shared by handlers and applications.
#[derive(Debug, Clone, Default)]
pub struct NetworkMetrics {
    inner: Arc<MetricsInner>,
}

#[derive(Debug, Default)]
struct MetricsInner {
    requests_total: AtomicU64,
    server_errors_total: AtomicU64,
}

impl NetworkMetrics {
    /// Read a lock-free snapshot of the counters.
    pub fn snapshot(&self) -> MetricsSnapshot {
        MetricsSnapshot {
            requests_total: self.inner.requests_total.load(Ordering::Relaxed),
            server_errors_total: self.inner.server_errors_total.load(Ordering::Relaxed),
        }
    }

    fn record(&self, status: u16) {
        self.inner.requests_total.fetch_add(1, Ordering::Relaxed);
        if status >= 500 {
            self.inner
                .server_errors_total
                .fetch_add(1, Ordering::Relaxed);
        }
    }
}

async fn collect_metrics(
    State(metrics): State<NetworkMetrics>,
    request: axum::http::Request<Body>,
    next: Next,
) -> Response {
    let response = next.run(request).await;
    metrics.record(response.status().as_u16());
    response
}

async fn health() -> &'static str {
    "ok"
}

async fn metrics_endpoint(State(metrics): State<NetworkMetrics>) -> String {
    let snapshot = metrics.snapshot();
    format!(
        "yunque_http_requests_total {}\nyunque_http_server_errors_total {}\n",
        snapshot.requests_total, snapshot.server_errors_total
    )
}

async fn websocket_endpoint(upgrade: WebSocketUpgrade) -> impl IntoResponse {
    upgrade.on_upgrade(websocket_echo)
}

async fn websocket_echo(mut socket: WebSocket) {
    while let Some(message) = socket.recv().await {
        let Ok(message) = message else {
            break;
        };

        match message {
            Message::Text(text) => {
                if socket.send(Message::Text(text)).await.is_err() {
                    break;
                }
            }
            Message::Binary(data) => {
                if socket.send(Message::Binary(data)).await.is_err() {
                    break;
                }
            }
            Message::Ping(data) => {
                if socket.send(Message::Pong(data)).await.is_err() {
                    break;
                }
            }
            Message::Pong(_) => {}
            Message::Close(_) => break,
        }
    }
}

/// Build a ready-to-run service router.
///
/// Routes:
/// - GET /health: health check.
/// - GET /ws: WebSocket echo endpoint.
/// - GET /metrics: plain-text request counters.
///
/// Applications can instead construct their own Axum router and pass it
/// directly to HttpServer::serve.
pub fn development_router(metrics: NetworkMetrics) -> Router {
    Router::new()
        .route("/health", get(health))
        .route("/ws", get(websocket_endpoint))
        .route("/metrics", get(metrics_endpoint))
        .layer(middleware::from_fn_with_state(
            metrics.clone(),
            collect_metrics,
        ))
        .with_state(metrics)
}

/// An asynchronous HTTP server backed by Tokio and Axum.
pub struct HttpServer {
    listener: TcpListener,
}

impl HttpServer {
    /// Bind a TCP listener for HTTP traffic.
    pub async fn bind<A: ToSocketAddrs>(address: A) -> Result<Self> {
        Ok(Self {
            listener: TcpListener::bind(address).await?,
        })
    }

    /// Return the actual listening address.
    pub fn local_addr(&self) -> Result<SocketAddr> {
        Ok(self.listener.local_addr()?)
    }

    /// Serve an Axum router until the server exits.
    pub async fn serve(self, app: Router) -> Result<()> {
        axum::serve(self.listener, app)
            .await
            .map_err(crate::YunqueError::Io)
    }

    /// Serve an Axum router and stop when the supplied future completes.
    pub async fn serve_with_shutdown<F>(self, app: Router, shutdown: F) -> Result<()>
    where
        F: Future<Output = ()> + Send + 'static,
    {
        axum::serve(self.listener, app)
            .with_graceful_shutdown(shutdown)
            .await
            .map_err(crate::YunqueError::Io)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn metrics_count_requests_and_server_errors() {
        let metrics = NetworkMetrics::default();
        metrics.record(200);
        metrics.record(404);
        metrics.record(503);

        assert_eq!(
            metrics.snapshot(),
            MetricsSnapshot {
                requests_total: 3,
                server_errors_total: 1,
            }
        );
    }

    #[tokio::test]
    async fn server_binds_to_ephemeral_port() {
        let server = HttpServer::bind("127.0.0.1:0").await.unwrap();
        assert_ne!(server.local_addr().unwrap().port(), 0);
    }

    #[tokio::test]
    async fn development_router_serves_health_and_tracks_requests() {
        let metrics = NetworkMetrics::default();
        let server = HttpServer::bind("127.0.0.1:0").await.unwrap();
        let address = server.local_addr().unwrap();
        let app = development_router(metrics.clone());
        let task = tokio::spawn(server.serve(app));

        let response = reqwest::get(format!("http://{address}/health"))
            .await
            .unwrap();
        assert_eq!(response.status(), reqwest::StatusCode::OK);
        assert_eq!(response.text().await.unwrap(), "ok");
        assert_eq!(metrics.snapshot().requests_total, 1);

        task.abort();
    }
}
