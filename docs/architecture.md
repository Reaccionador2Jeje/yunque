# Architecture

## Goals

YUNQUE is a Rust workspace for reusable networking and systems-engineering components. It is designed for both AtDev projects and external Rust developers.

## Dependency direction

```text
yunque-cli ───────┬──> yunque-network ──> yunque-core
                 └──> yunque-system ───> yunque-core
```

The core crate must not depend on CLI, operating-system presentation or higher-level services.

## Crates

- **yunque-core:** shared error and result types.
- **yunque-network:** TCP, UDP and DNS APIs. Tokio is the initial async runtime.
- **yunque-system:** portable host information based on the Rust standard library.
- **yunque-cli:** argument parsing and human-readable command output.

## Networking decisions

- Use established protocols and maintained libraries.
- TCP and UDP are transport primitives, not application protocols.
- DNS resolution delegates to the configured system resolver through Tokio.
- Do not add a custom wire protocol until a demonstrated interoperability or product requirement exists.
- TLS will use a maintained implementation such as rustls; YUNQUE will not implement cryptography itself.

## Compatibility

Linux is the first target. APIs should avoid unnecessary Linux-only assumptions so Windows and macOS support can be added and tested later.
