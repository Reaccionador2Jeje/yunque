# YUNQUE

**AtDev Systems Engineering**  
*Built in Rust. Engineered by AtDev.*

YUNQUE is a modular Rust platform for networking, system utilities and reusable software-engineering components. It provides practical networking primitives and services through Rust crates and a command-line interface.

## Current capabilities

- Asynchronous TCP clients and listeners using Tokio.
- UDP socket primitives.
- DNS resolution through the operating system's configured resolver.
- HTTP(S) client with GET and POST support.
- Optional outbound HTTP proxy configuration.
- HTTP server powered by Axum.
- WebSocket echo endpoint for bidirectional communication.
- Lightweight request and 5xx response counters.
- CLI for DNS lookups, TCP connectivity checks, HTTP requests and local servers.
- Basic host information and typed shared errors.
- Ergonomic Rust SDK facade with a unified `Yunque` client and workspace-wide CI.

HTTPS uses rustls-backed TLS with certificate verification enabled. YUNQUE does not implement cryptography or disable TLS validation.

## Requirements

- Rust stable (workspace MSRV: 1.75).
- Cargo.
- Linux is the first supported target. Other platforms are intended where Tokio and the dependencies support them.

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
cargo run -p yunque-cli -- network get https://example.com --proxy http://127.0.0.1:8080
cargo run -p yunque-cli -- network serve --bind 127.0.0.1:7878
cargo run -p yunque-cli -- network serve-http --bind 127.0.0.1:8080
cargo run -p yunque-cli -- system info
cargo run -p yunque-cli -- doctor
~~~

The TCP echo server and HTTP service bind to loopback by default. The HTTP service exposes:

| Route | Purpose |
| --- | --- |
| GET /health | Health check |
| GET /ws | WebSocket echo endpoint |
| GET /metrics | Plain-text request counters |

To test the HTTP service after starting it:

~~~bash
curl http://127.0.0.1:8080/health
curl http://127.0.0.1:8080/metrics
~~~

The WebSocket endpoint accepts a standard WebSocket connection and echoes text and binary messages. The metrics endpoint reports total requests and 5xx responses observed by the built-in router.

## Use the Rust SDK

Add the SDK crate to a Rust project:

~~~toml
[dependencies]
yunque-sdk = { git = "https://github.com/Reaccionador2Jeje/yunque" }
~~~

Then use the unified facade:

~~~rust
use yunque_sdk::Yunque;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let yunque = Yunque::new()?;
    let response = yunque.http().get("https://example.com").await?;

    println!("HTTP status: {}", response.status);
    println!("Host OS: {}", yunque.system_info().operating_system);
    Ok(())
}
~~~

For outbound proxy use, construct the facade with
`Yunque::with_proxy("http://127.0.0.1:8080")?`. TLS certificate
verification remains enabled.

## Workspace

| Crate | Responsibility |
| --- | --- |
| yunque-core | Shared result and error types |
| yunque-network | TCP, UDP, DNS, HTTP(S), HTTP server, WebSocket and metrics |
| yunque-system | Basic host information |
| yunque-sdk | Public facade for downstream Rust developers |
| yunque-cli | User-facing command-line interface |

## Design principles

- Rust for all first-party implementation code.
- Standards-based networking; no home-grown cryptography or replacement transport protocols.
- Async APIs with explicit ownership and typed errors.
- Small crates with clear dependency direction.
- TLS certificate verification stays enabled.
- Services bind to loopback by default in the CLI.
- No silent claims: capabilities are documented only when implemented and tested.

## Roadmap

1. **Foundation:** workspace, shared errors, CLI and CI. (Implemented)
2. **Network core:** TCP, UDP, DNS and HTTP(S) client. (Implemented)
3. **Network services:** HTTP server, WebSocket echo, outbound proxy support and request metrics. (Implemented; CI passed)
4. **Developer SDK:** unified `Yunque` facade, public service exports and usage example. (Initial API implemented; compatibility policy remains)
5. **Systems tooling:** process/resource inspection and build utilities.
6. **1.0:** compatibility, security review, documentation and release criteria.

## License

MIT. See LICENSE.
