# Prompt Engineer

Rust-first, offline-by-default LLM prompt compiler with an optional Apple Foundation Models bridge. The portable build and CI baseline are merged; runtime behavior and optimization effectiveness are not yet validated.

## Engineering navigation
- [Gated roadmap](ROADMAP.md)
- [Agent execution instructions](AGENTS.md)
- [Current status and evidence](docs/STATUS.md)
- [Validation requirements](docs/VALIDATION.md)

Current pass: M01-P01 — implementation merged and CI passed on Linux and macOS; maintainer acceptance is pending. Next pass: M01-P02 — define the deterministic compiler contract and split the Rust library and CLI. Apple hardware validation follows the bounded backend protocol gate.

## Local development

```sh
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
cargo build --locked --release
```

The current release executable is a command-line scaffold, not a macOS desktop app. The optional Apple bridge requires macOS 26 and Apple Intelligence; no hosted inference, telemetry, or prompt history is enabled.
