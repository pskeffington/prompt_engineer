# Prompt Engineer — gated engineering roadmap

## Objective
Deliver a Rust-first, offline-by-default prompt compiler that improves downstream task completion without changing user intent, with optional Apple Foundation Models inference and a portable local backend. No optimization claim until measured against raw prompts.

Baseline inspected at `fc689b96752c9f4591d69989d86247b1b9488745`; the current default branch also includes merged M01-P01 implementation `b2538f81b75be54d46553f95212da8c25f1e9bba`. Rust CLI and Swift bridge exist; runtime or hardware acceptance is not established. Earlier inspection found duplicated query/refinement, whitespace trimming, unbounded I/O and no timeout in the wrapper, and a substring test insufficient for semantic preservation. Reassess these findings against current source before implementation.

## Milestones and gates
| ID | Outcome | Accountable role | Dependency | Status |
|---|---|---|---|---|
| M01 | Reproducible portable core | Rust lead | baseline | IN PROGRESS — P01 merged; maintainer acceptance pending |
| M02 | Bounded backend protocol and local Apple inference | Platform lead | M01 | NOT STARTED |
| M03 | Intent-preserving compiler and target profiles | NLP lead | M02 protocol | NOT STARTED |
| M04 | Reproducible optimization evaluation | Evaluation lead | M03 | NOT STARTED |
| M05 | Linux local inference parity | Linux lead | M02 protocol | NOT STARTED |
| M06 | Accessible native desktop workflow | UI lead | M03, M04, M05 | NOT STARTED |
| M07 | Release and security acceptance | Release lead | M01–M06 | NOT STARTED |

Roles are responsibilities, not claimed agent assignments. Maintainer approves gates; independent QA/security reviews must be recorded separately.

## Execution queue
Each pass starts from current main and its listed prerequisites. Work on a scoped branch, inspect diff, run checks, record exact commit/toolchain/commands/results in docs/STATUS.md. On failure retain logs, leave gate open and revert only the failed scoped change if needed. Do not weaken tests. Evidence must be tied to the tested commit; no raw private prompts in Git.

| Pass | Entry | Implementation / deliverable | Exit gate |
|---|---|---|---|
| M01-P01 | baseline | Baseline build: inspect toolchains, format, fix real lint/build failures; Cargo.lock and Linux/macOS CI | cargo fmt --check; cargo clippy --locked --all-targets -- -D warnings; cargo test --locked; cargo build --locked --release on both OS; record logs. **Merged; CI passed; maintainer acceptance pending.** |
| M01-P02 | P01 | Split src/lib.rs, src/main.rs; deterministic compiler with explicit input/output contract; tests/fixtures | exact preservation of original query bytes in separate field, Unicode/empty/whitespace and invalid UTF-8 tests; stable output across repeated runs |
| M02-P01 | M01 | src/backend/ protocol, typed errors, mock backend, subprocess supervision | bounded input/output, concurrent pipe draining, deadline, kill/reap, nonzero status, malformed output, unavailable helper tests; no shell interpolation |
| M02-P02 | M02-P01 | apple/Bridge.swift and build script; availability and explicit backend selection; structured JSON exchange | compile with installed compatible SDK on Apple Silicon macOS 26+; real inference with network disabled, model unavailable/refusal/oversize cases, no silent cloud fallback; record OS/SDK/model availability |
| M02-P03 | M02-P02 | Evaluate alternative native Apple CLI if officially supported | official API documentation and local capability probe; adopt only if equivalent privacy, error and version behavior; otherwise defer |
| M03-P01 | M02-P01 | src/intent/ and src/validate/; structured intent, constraints, identifiers, output format | adversarial fixture suite, reject conflicting or invented requirements; original recoverable; user review on uncertain rewrite |
| M03-P02 | M03-P01 | src/profiles/ for generic, GPT, Claude, Gemini, local models; versioned profile metadata | official guidance links and date per profile; target-specific token estimates labeled; no unsupported model assumptions; snapshot tests |
| M04-P01 | M03-P02 | eval/ corpus, rubric, runner and manifest | freeze task set, splits, evaluator rubric and thresholds before comparative run; no private data; raw/deterministic/AI variants paired by task and target model |
| M04-P02 | M04-P01, M02-P02 | eval/results/ aggregate evaluation | blinded scoring; report task success, constraint retention, hallucinated requirements, actual tokens where available, p50/p95 latency, paired uncertainty and failure cases; no release claim unless gate passes |
| M05-P01 | M02-P01 | Linux local adapter with explicit model path, pinned model/version/license | offline Arch Linux smoke test; same protocol/limits/refusal semantics; no implicit network/model downloads |
| M06-P01 | M03, M04, M05 | desktop prototype: original/optimized diff, copy, backend/profile, diagnostics | keyboard navigation, screen-reader labels, clear unavailable state; no auto-send or default history; macOS and Linux manual inspection |
| M07-P01 | M06 | dependency/license inventory, threat model, security audit, packaging and rollback | reproducible artifacts, hashes, clean-machine install/uninstall, no unresolved critical/high findings, QA and security signoff |
| M07-P02 | M07-P01 | release notes and operational docs | maintainer acceptance at exact release ref; no publishing until authorized |

## Gate policy
Proposed evaluation thresholds (confirm/freeze in M04-P01): zero dropped explicit hard constraints or invented hard requirements on critical fixtures; no observed critical privacy failures; paired task-success difference lower 95% confidence bound >= -5 percentage points versus raw prompts; demonstrate either positive task-success improvement or lower median target-input token use without breaching quality gate. Report uncertainty, sample size, refusals and full failure counts. If insufficient power, report inconclusive, not accepted. Compare actual total pipeline cost/latency as well as target tokens. No production speed threshold until measured baseline.

## Decisions and risks
- D01 Rust owns portable logic; Swift is a narrow optional adapter. Apple first; Linux adapter follows common protocol. No GUI framework selection before core validation.
- D02 local-only default; no automatic upload, telemetry, history, or fallback to hosted models. Explicit consent required for future remote integrations.
- R01 Apple hardware/SDK/model availability is unverified. Platform lead records real-machine evidence; hosted CI is not a substitute.
- R02 semantic rewrite can introduce instructions or omit details. NLP lead isolates source from candidate and fails closed on hard-constraint conflict. Model output is untrusted data, never executed.
- R03 subprocess hangs, memory growth, executable trust. Platform lead enforces bounded process lifetime and trusted explicit path.
- R04 optimizer may increase token count or degrade quality. Evaluation lead compares against raw input and deterministic control; defer claims if inconclusive.
- R05 dependencies may introduce licensing or supply-chain exposure. Release lead reviews pinned versions and licenses before adoption.

See [validation](docs/VALIDATION.md), [status](docs/STATUS.md), and [agent execution instructions](AGENTS.md).
