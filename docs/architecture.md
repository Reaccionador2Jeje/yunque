# Architecture

## Goals

YUNQUE is a Rust workspace for reusable networking and systems-engineering components. It is designed for both AtDev projects and external Rust developers.

## Dependency direction

~~~text
yunque-cli ───────┬──> yunque-network ──> yunque-core
                 ├──> yunque-system
                 └──> yunque-sdk (downstream facade)
yunque-sdk ──────┬──> yunque-network
                 ├──> yunque-system
                 └──> yunque-core
~~~

The core crate must not depend on CLI, operating-system presentation or higher-level services.

## Crates

- **yunque-core:** shared error and result types.
- **yunque-network:** TCP, UDP, DNS, HTTP(S) client, HTTP server, WebSocket echo and request metrics.
- **yunque-system:** portable host information based on the Rust standard library.
- **yunque-sdk:** ergonomic facade that re-exports supported public APIs.
- **yunque-cli:** argument parsing and human-readable command output.

## Networking decisions

- Use established protocols and maintained libraries.
- TCP and UDP are transport primitives, not application protocols.
- DNS resolution delegates to the configured system resolver through Tokio.
- HTTPS uses a maintained rustls-backed HTTP client with certificate verification enabled.
- The HTTP server and WebSocket endpoint use Axum rather than a custom protocol implementation.
- Outbound proxying is configured through reqwest's maintained proxy support.
- Metrics are lightweight in-process counters; they are not a replacement for a full telemetry backend.
- YUNQUE will not implement cryptography itself.

## Service endpoints

The built-in development router exposes:

- GET /health: health status.
- GET /ws: WebSocket echo endpoint for text and binary frames.
- GET /metrics: plain-text request and server-error counters.

Applications can supply their own Axum router to HttpServer::serve or serve_with_shutdown.

## Compatibility

Linux is the first target. APIs should avoid unnecessary Linux-only assumptions so Windows and macOS support can be added and tested later.
