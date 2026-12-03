# ah-platform-conformance.rs

Cross-repository conformance harness for Atto Holdings.

## Mission and scope

Test conservation, authentication, payment lifecycle and failure/retry contracts. These are target capabilities, not a claim of current implementation.

## Repository relationships

- [ah-financial-core.rs](https://github.com/atto-holdings/ah-financial-core.rs)
- [ah-ledger.rs](https://github.com/atto-holdings/ah-ledger.rs)
- [ah-platform-sandbox.rs](https://github.com/atto-holdings/ah-platform-sandbox.rs)
- [ah-formal-verification.rs](https://github.com/atto-holdings/ah-formal-verification.rs)

Organization policy: [.github](https://github.com/atto-holdings/.github). Architecture: [atto-holdings-docs](https://github.com/atto-holdings/atto-holdings-docs). These links describe intended boundaries, not necessarily existing Cargo dependencies.

## Engineering and verification

Rust 2024 for Rust code; no Python source, scripts or tooling. For initialized Cargo projects: `cargo fmt --all -- --check`, `cargo clippy --all-targets --all-features -- -D warnings`, `cargo test --all-targets --all-features`. Add repository-specific invariant and integration tests; apply organization checks to non-Cargo repositories.

## Current implementation (December 3, 2026)

A Rust 2024 conformance crate with a checked-money, lending, ledger and authorization integration scenario. It uses commit-pinned source snapshots with a [blob identity manifest](SNAPSHOTS.sha) verified by CI. Independently versioned dependencies and automatic upstream-drift detection remain future work.

Root Cargo manifest and local CI configuration are present on `main`. CI includes tracked Python-artifact rejection; execution and complete coverage are not established by this audit.


CI alignment: [PR #2](https://github.com/atto-holdings/ah-platform-conformance.rs/pull/2) passed executed Python artifact, Rust formatting, Clippy, locked debug and release test steps and was merged. Local CI uses pinned checkout and disabled credential persistence. Shared workflow adoption and production readiness remain separate gates.

## Readiness

Development only. Use synthetic data and simulated funds; no production, custody, licensing or regulated-service claims until independently approved.

## Ownership and integration boundaries

Test consumer-facing contracts across `ah-financial-core.rs`, `ah-ledger.rs`, `ah-lending.rs` and `ah-authorization.rs`; `ah-platform-sandbox.rs` exercises product workflows; `ah-formal-verification.rs` checks smaller models. No runtime service should depend on the harness.

## Implementation baseline and next milestones

The initial harness uses commit-pinned source snapshots and verifies their Git blob identities in CI; it does not establish live service compatibility.

Refresh pinned snapshots; add cross-entity, multi-asset, failure and replay scenarios; migrate to explicit versioned dependencies when available.

Keep the status and links current when a contract or milestone changes. All examples and tests must use synthetic data; no live financial operations.

## Engineering context and integration contract

**Layer:** Cross-system assurance. Consume pinned domain contracts and implementation snapshots; sandbox supplies scenarios and formal verification checks bounded invariants.

### Representative scenario

Submit a synthetic transfer, replay its operation ID, and compare balances, result and audit evidence across components.

### Next acceptance gate

Record source and compiler identities, negative tests and snapshot drift; later compare Atto guest results.

### Contribution and evidence

Keep the existing current-status section accurate. Review the [engineering charter](https://github.com/atto-holdings/.github/blob/main/AGENTS.md), [group architecture](https://github.com/atto-holdings/atto-holdings-docs) and [production gates](https://github.com/atto-holdings/ah-holdings/blob/main/PRODUCTION-GATES.md). This scenario is a target, not an assertion that it executes today. Changes must preserve privacy, explicit authorization and synthetic-only operation. No Python.

## Payment/evidence wire conformance

[Merged PR #8](https://github.com/atto-holdings/ah-platform-conformance.rs/pull/8) uses exact Git-blob-verified source snapshots to compare an actual validated payment plan with the signed Ed25519 fixture's canonical plan bytes. See [design and pinned commits](docs/payment-evidence-wire.md) and [successful CI](https://github.com/atto-holdings/ah-platform-conformance.rs/actions/runs/47183537588). Signature verification is tested separately in the upstream crypto crate. This is one positive interoperability vector, not an integrated payment/receipt/database service or Atto guest qualification.

## Cross-organization finance collaboration

- **Design peer:** [atto-xo-conformance-tests](https://github.com/atto-xo/atto-xo-conformance-tests). Exchange synthetic golden and negative fixtures; distinguish modeled and executed evidence.
- **Local integration:** Use the related repositories and ownership boundaries above as planned contracts, not as proof of existing imports.
- **[Questor Ledger](https://github.com/questor-ledger):** candidate for a design comparison; inventory and interfaces remain unverified.
- **Evidence:** Exchange reviewed synthetic fixtures and versioned contracts only, with source revisions, negative cases and executed results. Do not exchange customer records, secrets, licensed feeds or balance access. Collaboration is proposed, not implemented or production-qualified.
