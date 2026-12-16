//! Public SDK facade for applications built with YUNQUE.
//!
//! The SDK re-exports supported APIs without requiring downstream projects
//! to depend on every internal crate individually.

pub use yunque_core::{Result, YunqueError};
pub use yunque_network as network;
pub use yunque_system as system;

/// Commonly used YUNQUE APIs.
pub mod prelude {
    pub use yunque_core::{Result, YunqueError};
    pub use yunque_network::{
        dns,
        http::{HttpClient, HttpResponse},
        tcp::{TcpClient, TcpServer},
        udp::UdpEndpoint,
    };
    pub use yunque_system::SystemInfo;
}
