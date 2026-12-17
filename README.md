# YUNQUE

**AtDev Systems Engineering**  
*Built in Rust. Engineered by AtDev.*

YUNQUE is a modular Rust platform for networking, HTTP backends, system utilities and reusable software-engineering components.

## Current capabilities

- Asynchronous TCP clients and listeners using Tokio.
- UDP socket primitives and system DNS resolution.
- HTTP(S) client with GET/POST support and optional outbound proxy.
- HTTP application runtime built on Axum.
- Self-hosted backend server with graceful shutdown.
- Embeddable backend router for external hosting runtimes.
- WebSocket endpoint and lightweight request metrics.
- CLI for networking, backend startup and host diagnostics.
- Public Rust SDK facade.

HTTPS uses rustls-backed TLS with certificate verification enabled. YUNQUE does not implement cryptography or disable TLS validation.

## Backend

YUNQUE Backend provides one application router with two hosting paths:

1. **Self-hosted:** run the Tokio/Axum HTTP server on a Linux machine or another supported host.
2. **Embedded:** export the Axum router and mount it inside a hosting provider's runtime.

The embedded mode makes handlers reusable by provider adapters, but it is not a complete serverless platform by itself. Scale-to-zero, invocation scheduling, tenant isolation, distributed autoscaling and durable storage require an external execution provider.

Start the built-in backend:

~~~bash
cargo run -p yunque-cli -- backend start --bind 127.0.0.1:8080
~~~

Inspect backend modes:

~~~bash
cargo run -p yunque-cli -- backend info
~~~

Built-in routes: GET /health, GET /ws and GET /metrics.

### Build an application

~~~toml
[dependencies]
yunque-backend = { git = "https://github.com/Reaccionador2Jeje/yunque" }
~~~

~~~rust
use yunque_backend::{axum::routing::get, BackendApp};

async fn hello() -> &'static str {
    "Hello from YUNQUE"
}

fn app() -> yunque_backend::axum::Router {
    BackendApp::new()
        .route("/hello", get(hello))
        .into_router()
}
~~~

The returned router can be passed to YUNQUE's HttpServer or mounted by a compatible provider adapter. The built-in server binds to loopback by default; expose it publicly only behind a suitable firewall or reverse proxy.

## Requirements

- Rust stable (workspace MSRV: 1.75).
- Cargo.
- Linux is the first supported target.

## Build and test

~~~bash
git clone https://github.com/Reaccionador2Jeje/yunque.git
cd yunque
cargo fmt --all -- --check
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo build --workspace --release
~~~

## CLI

~~~bash
cargo run -p yunque-cli -- --help
cargo run -p yunque-cli -- network dns example.com --port 443
cargo run -p yunque-cli -- network check example.com:443
cargo run -p yunque-cli -- network get https://example.com
cargo run -p yunque-cli -- network serve-http --bind 127.0.0.1:8080
cargo run -p yunque-cli -- backend start --bind 127.0.0.1:8080
cargo run -p yunque-cli -- backend info
cargo run -p yunque-cli -- system info
cargo run -p yunque-cli -- doctor
~~~

## Workspace

| Crate | Responsibility |
| --- | --- |
| yunque-core | Shared result and error types |
| yunque-network | TCP, UDP, DNS, HTTP(S), WebSocket and server primitives |
| yunque-backend | HTTP application and embeddable backend runtime |
| yunque-system | Basic host information |
| yunque-sdk | Public Rust SDK facade |
| yunque-cli | User-facing command-line interface |

## Design principles

- Rust for all first-party implementation code.
- Standards-based networking and maintained protocol libraries.
- Async APIs with explicit ownership and typed errors.
- TLS certificate verification remains enabled.
- Loopback is the default bind address.
- Serverless infrastructure claims are made only when a real provider adapter exists.

## Roadmap

1. Core networking and HTTP service. (Implemented)
2. Developer SDK. (Initial API implemented)
3. YUNQUE Backend self-hosted and embeddable runtime. (Initial runtime implemented)
4. Provider adapters for managed invocation, scale-to-zero and resource isolation. (Planned)
5. Production hardening: authentication, configurable CORS, quotas, secret injection and observability.

## License

MIT. See LICENSE.
