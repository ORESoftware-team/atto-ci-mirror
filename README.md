# ah-formal-verification.rs

Formal assurance and property-based verification for Atto Holdings.

## Mission and scope

Prove bounded accounting conservation, checked arithmetic and authorization invariants; distinguish proofs from randomized testing. These are target capabilities, not a claim of current implementation.

## Repository relationships

- [ah-financial-core.rs](https://github.com/atto-holdings/ah-financial-core.rs)
- [ah-ledger.rs](https://github.com/atto-holdings/ah-ledger.rs)
- [ah-authorization.rs](https://github.com/atto-holdings/ah-authorization.rs)
- [ah-platform-conformance.rs](https://github.com/atto-holdings/ah-platform-conformance.rs)

Organization policy: [.github](https://github.com/atto-holdings/.github). Architecture: [atto-holdings-docs](https://github.com/atto-holdings/atto-holdings-docs). These links describe intended boundaries, not necessarily existing Cargo dependencies.

## Engineering and verification

Rust 2024; no Python source, scripts or tooling. For initialized Cargo projects: `cargo fmt --all -- --check`, `cargo clippy --all-targets --all-features -- -D warnings`, `cargo test --all-targets --all-features`. Add boundary, invariant, failure and cross-repository contract tests.

## Current implementation (December 3, 2026)

A Rust 2024 bounded reference-model test enumerates 50,625 four-event ledger histories using copied ledger source. This is finite exhaustive testing, not an unbounded machine-checked proof.

Root Cargo manifest and local CI configuration are present on `main`. CI includes tracked Python-artifact rejection; execution and complete coverage are not established by this audit.


CI alignment: [PR #2](https://github.com/atto-holdings/ah-formal-verification.rs/pull/2) passed executed Python artifact, Rust formatting, Clippy, locked debug and release test steps and was merged. Local CI uses pinned checkout and disabled credential persistence. Shared workflow adoption and production readiness remain separate gates.

## Readiness

Development only. Use synthetic data and simulated funds; no production, custody, licensing or regulated-service claims until independently approved.

## Ownership and integration boundaries

Owns executable models and machine-checkable claims for financial and security invariants. Ledger, financial core and authorization provide implementations under test; conformance tests cross-component behavior. Verification is not a runtime dependency and does not grant release approval.

## Implementation baseline and next milestones

The initial bounded ledger model exhaustively evaluates 50,625 four-event histories; the CI test passed before the implementation PR was merged. See [verification run](https://github.com/atto-holdings/ah-formal-verification.rs/actions/runs/47163141420). The domain is two accounts, one asset, three identifiers and amounts from -2 to 2. This is not an unbounded proof.

Expand to overflow, multi-asset accounting, concurrency and crash recovery; introduce Kani/Verus with explicit assumptions, proof coverage and counterexample handling. Keep source snapshots pinned and verify their blob identities in CI.

Keep the status and links current when a contract or milestone changes. All examples and tests must use synthetic data; no live financial operations.

## Engineering context and integration contract

**Layer:** Invariant assurance. Ledger, financial core and authorization supply implementations; conformance consumes results.

### Representative scenario

Enumerate bounded histories including duplicate identifiers, rejected postings and replay; distinguish finite coverage from mathematical proof.

### Next acceptance gate

Extend to multi-asset, overflow and concurrency; record proof assumptions and actual tool output.

### Contribution and evidence

Keep the existing current-status section accurate. Review the [engineering charter](https://github.com/atto-holdings/.github/blob/main/AGENTS.md), [group architecture](https://github.com/atto-holdings/atto-holdings-docs) and [production gates](https://github.com/atto-holdings/ah-holdings/blob/main/PRODUCTION-GATES.md). This scenario is a target, not an assertion that it executes today. Changes must preserve privacy, explicit authorization and synthetic-only operation. No Python.

## Cross-organization finance collaboration

- **Design peer:** [atto-xo-conformance-tests](https://github.com/atto-xo/atto-xo-conformance-tests). Compare machine-checkable conservation, arithmetic and lifecycle invariants with satisfiable controls and executed receipts.
- **Local integration:** Use the related repositories and ownership boundaries above as planned contracts, not as proof of existing imports.
- **[Questor Ledger](https://github.com/questor-ledger):** candidate for a design comparison; inventory and interfaces remain unverified.
- **Evidence:** Exchange reviewed synthetic fixtures and versioned contracts only, with source revisions, negative cases and executed results. Do not exchange customer records, secrets, licensed feeds or balance access. Collaboration is proposed, not implemented or production-qualified.
