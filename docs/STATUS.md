# Engineering status

2026-12-05 — source inspected at baseline 935a5a2821fc7e8e8590cfb64842bfa97e62d50d. M01-P01 local macOS checks passed with preinstalled Rust 1.99.1 selected explicitly. The first CI attempt failed at startup because repo settings restrict actions; after removing third-party actions, both Linux and macOS jobs passed on commit b98ac9f4e79580638a5a541f1736db7cd564db16 (run 47488514647). No milestone accepted pending maintainer review.

Active next pass: M01-P01 (READY). Owner role: Rust lead. Deliverable: reproducible locked build and CI matrix. Apple hardware gate M02-P02 remains pending, dependent on protocol and compatible hardware.

## Evidence log
| Date | Pass | Ref | Command / observed result | Status | Reviewer |
|---|---|---|---|---|---|
| 2026-12-05 | M01-P01 | b98ac9f4e79580638a5a541f1736db7cd564db16 | Apple Silicon macOS 15.5; rustc/cargo 1.99.1 (`RUSTUP_TOOLCHAIN=stable`); `cargo fmt --check`, `cargo clippy --locked --all-targets -- -D warnings`, `cargo test --locked` (1 test), and `cargo build --locked --release` PASS. GitHub Actions run 47488514647: `Rust (ubuntu-latest)` and `Rust (macos-latest)` passed all four gates. | READY for maintainer review; not accepted | Pending |

Append actual evidence for each pass, including OS, architecture, compiler versions, exit status, artifact/log reference, and outstanding defects. Do not mark ACCEPTED until all exit checks and required reviews are recorded.
