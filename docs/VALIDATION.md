# Acceptance gates
- Run cargo fmt --check, cargo clippy --all-targets -- -D warnings and cargo test on Linux and macOS.
- Build bridge on Apple Silicon macOS 26+ with Apple Intelligence enabled: swiftc -parse-as-library -target arm64-apple-macos26.0 apple/Bridge.swift -o apple/apple-bridge
- Verify offline operation, unavailable model handling, oversized inputs, invalid UTF-8 and preservation of original constraints.
- Compare raw, deterministic and model-assisted prompts using blinded task-completion evaluations, constraint retention, target-model token counts and latency. Do not claim improvement before measurement.
- Add subprocess deadlines, input/output limits and structured semantic checks before production.
- Investigate macOS 27 fm CLI and Linux local backend as separate follow-up adapters.
