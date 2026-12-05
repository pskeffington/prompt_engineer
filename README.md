# Prompt Engineer

Rust-first, offline-by-default LLM prompt compiler with an optional Apple Foundation Models bridge. Early scaffold; runtime and optimization effectiveness are not yet validated.

## Engineering navigation
- [Gated roadmap](ROADMAP.md)
- [Agent execution instructions](AGENTS.md)
- [Current status and evidence](docs/STATUS.md)
- [Validation requirements](docs/VALIDATION.md)

Next pass: M01-P01 — reproducible portable build and CI. Apple hardware validation follows the bounded backend protocol gate.

## Local development

```sh
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
cargo build --locked --release
```

The current release executable is a command-line scaffold, not a macOS desktop app. The optional Apple bridge requires macOS 26 and Apple Intelligence; no hosted inference, telemetry, or prompt history is enabled.
