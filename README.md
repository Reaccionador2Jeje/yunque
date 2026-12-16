# YUNQUE

**AtDev Systems Engineering**  
*Built in Rust. Engineered by AtDev.*

YUNQUE is a modular Rust platform for networking, system utilities and reusable software-engineering components. Its first delivery focuses on practical networking primitives and a command-line interface that developers can use independently or embed through Rust crates.

## Current status

YUNQUE is under active development. The first foundation release provides:

- An asynchronous TCP client and listener built on Tokio.
- UDP socket primitives.
- Asynchronous DNS resolution through the operating system resolver.
- A CLI for DNS lookups, TCP connectivity checks and a TCP echo server.
- Basic host information.
- Typed shared errors and a workspace-wide CI pipeline.

HTTP, TLS, WebSocket, proxy support, advanced metrics and the broader build/engine subsystems are planned; they are **not** claimed as implemented in this release.

## Requirements

- Rust stable (1.75 or newer).
- Cargo.
- Linux is the first supported target. Other platforms are intended where Tokio supports them.

## Build and test

```bash
git clone https://github.com/Reaccionador2Jeje/yunque.git
cd yunque
cargo fmt --all -- --check
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo build --workspace --release
```

## CLI

Run commands from the workspace:

```bash
cargo run -p yunque-cli -- --help
cargo run -p yunque-cli -- network dns example.com --port 443
cargo run -p yunque-cli -- network check example.com:443
cargo run -p yunque-cli -- network serve --bind 127.0.0.1:7878
cargo run -p yunque-cli -- system info
```

The TCP server is an echo server intended for local development and testing. Bind it to loopback unless you deliberately need network access and understand the exposure.

## Workspace

| Crate | Responsibility |
| --- | --- |
| `yunque-core` | Shared result and error types |
| `yunque-network` | TCP, UDP and DNS primitives |
| `yunque-system` | Basic host information |
| `yunque-cli` | User-facing command-line interface |

## Design principles

- Rust for all first-party implementation code.
- Standards-based networking; no home-grown cryptography or replacement transport protocols.
- Async APIs with explicit ownership and typed errors.
- Small crates with clear dependency direction.
- No silent claims: planned capabilities remain documented as planned until implemented and tested.

## Roadmap

1. **Foundation:** workspace, shared errors, CLI, CI. (In progress)
2. **Network core:** TCP, UDP, DNS and local integration tests. (In progress)
3. **Network services:** HTTP, TLS and WebSocket integrations.
4. **Developer SDK:** stable public APIs and examples.
5. **Systems tooling:** process/resource inspection and build utilities.
6. **1.0:** compatibility, security review, documentation and release criteria.

## License

MIT. See [LICENSE](LICENSE).
