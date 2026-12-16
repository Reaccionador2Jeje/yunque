# Contributing

Thanks for considering a contribution to YUNQUE.

## Development setup

Install stable Rust with the `rustfmt` and `clippy` components, then run:

```bash
cargo fmt --all -- --check
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
```

## Guidelines

- Keep first-party implementation code in Rust.
- Prefer small, focused crates and public APIs with rustdoc examples.
- Use Tokio for asynchronous networking in the initial implementation.
- Return typed errors; do not silently discard I/O failures.
- Do not implement cryptographic primitives. Integrate maintained, reviewed libraries when TLS is introduced.
- Add unit or integration tests for behavior changes.
- Document platform limitations and breaking changes.
- Do not mark planned functionality as implemented.

## Pull requests

Describe the problem, the design decision, how it was tested, and any compatibility impact. Keep changes focused and ensure CI passes.
