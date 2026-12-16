# Architecture

## Goals

YUNQUE is a Rust workspace for reusable networking and systems-engineering components. It is designed for both AtDev projects and external Rust developers.

## Dependency direction

```text
yunque-cli ───────┬──> yunque-network ──> yunque-core
                 ├──> yunque-system
                 └──> yunque-sdk (downstream facade)
yunque-sdk ──────┬──> yunque-network
                 ├──> yunque-system
                 └──> yunque-core
```

The core crate must not depend on CLI, operating-system presentation or higher-level services.

## Crates

- **yunque-core:** shared error and result types.
- **yunque-network:** TCP, UDP, DNS and HTTP(S) client APIs. Tokio is the initial async runtime; reqwest uses rustls for HTTPS.
- **yunque-system:** portable host information based on the Rust standard library.
- **yunque-sdk:** ergonomic facade that re-exports the supported public APIs.
- **yunque-cli:** argument parsing and human-readable command output.

## Networking decisions

- Use established protocols and maintained libraries.
- TCP and UDP are transport primitives, not application protocols.
- DNS resolution delegates to the configured system resolver through Tokio.
- HTTPS uses a maintained rustls-backed HTTP client with certificate verification enabled.
- Do not add a custom wire protocol until a demonstrated interoperability or product requirement exists.
- YUNQUE will not implement cryptography itself.

## Compatibility

Linux is the first target. APIs should avoid unnecessary Linux-only assumptions so Windows and macOS support can be added and tested later.
