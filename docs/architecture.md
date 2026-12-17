# Architecture

## Goals

YUNQUE is a Rust workspace for reusable networking, backend and systems-engineering components.

## Dependency direction

~~~text
yunque-cli ───────┬──> yunque-backend ──> yunque-network ──> yunque-core
                 ├──> yunque-network
                 └──> yunque-system
yunque-sdk ──────┬──> yunque-backend
                 ├──> yunque-network
                 ├──> yunque-system
                 └──> yunque-core
~~~

## Crates

- **yunque-core:** shared error and result types.
- **yunque-network:** TCP, UDP, DNS, HTTP(S) client, HTTP server, WebSocket echo and request metrics.
- **yunque-backend:** application router, built-in service endpoints and provider-embeddable Axum router.
- **yunque-system:** portable host information.
- **yunque-sdk:** ergonomic facade and public re-exports.
- **yunque-cli:** command-line interface.

## Backend execution model

BackendApp owns an Axum router and exposes into_router() for hosting. Applications register method routers with route(path, methods). The same router can be served by YUNQUE's Tokio-based HTTP server or mounted inside an external runtime.

The self-hosted mode requires a running host. The embedded mode supplies reusable request handlers, not a complete serverless control plane. A provider must supply invocation scheduling, scale-to-zero, isolation, resource limits, distributed scaling and durable storage. No such provider adapter is claimed as implemented yet.

The CLI exposes yunque backend start for self-hosting and yunque backend info to describe execution modes.

## Built-in service endpoints

- GET /health: health status.
- GET /ws: WebSocket echo for text and binary frames.
- GET /metrics: plain-text request and server-error counters.

The /health, /ws and /metrics paths are reserved by the default BackendApp.

## Security posture

The CLI binds to loopback by default. Public deployment should use an explicitly configured bind address behind a firewall or reverse proxy. Authentication, configurable CORS, quotas, secret injection and tenant isolation remain production-hardening work; they are not silently enabled with insecure defaults.

## Compatibility

Linux is the first target. APIs avoid unnecessary Linux-only assumptions where practical.
