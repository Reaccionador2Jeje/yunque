//! Public SDK facade for applications built with YUNQUE.
//!
//! The SDK re-exports supported APIs and provides a small, ergonomic entry
//! point for applications that need the common HTTP and host-information APIs.

use yunque_core::Result;

/// A ready-to-use YUNQUE client facade.
///
/// This type intentionally keeps configuration explicit: use
/// `Yunque::new` for direct connections or `Yunque::with_proxy` when
/// outbound HTTP traffic must use a proxy.
pub struct Yunque {
    http: yunque_network::http::HttpClient,
    system: yunque_system::SystemInfo,
}

impl Yunque {
    /// Create a client using secure HTTP defaults.
    pub fn new() -> Result<Self> {
        Ok(Self {
            http: yunque_network::http::HttpClient::new()?,
            system: yunque_system::SystemInfo::collect(),
        })
    }

    /// Create a client that sends outbound HTTP(S) requests through a proxy.
    pub fn with_proxy(proxy_url: &str) -> Result<Self> {
        Ok(Self {
            http: yunque_network::http::HttpClient::with_proxy(proxy_url)?,
            system: yunque_system::SystemInfo::collect(),
        })
    }

    /// Access the configured asynchronous HTTP client.
    pub fn http(&self) -> &yunque_network::http::HttpClient {
        &self.http
    }

    /// Return the host information captured when this facade was created.
    pub fn system_info(&self) -> &yunque_system::SystemInfo {
        &self.system
    }
}

pub use yunque_core::{Result as YunqueResult, YunqueError};
pub use yunque_network as network;
pub use yunque_system as system;

/// Commonly used YUNQUE APIs.
pub mod prelude {
    pub use crate::Yunque;
    pub use yunque_core::{Result, YunqueError};
    pub use yunque_network::{
        dns,
        http::{HttpClient, HttpResponse},
        service::{development_router, HttpServer, MetricsSnapshot, NetworkMetrics},
        tcp::{TcpClient, TcpServer},
        udp::UdpEndpoint,
    };
    pub use yunque_system::SystemInfo;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn facade_exposes_host_information() {
        let client = Yunque::new().expect("HTTP client should initialize");
        let info = client.system_info();
        assert!(!info.operating_system.is_empty());
        assert!(!info.architecture.is_empty());
    }

    #[test]
    fn facade_rejects_invalid_proxy_configuration() {
        assert!(Yunque::with_proxy("not a proxy URL").is_err());
    }
}
