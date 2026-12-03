# ah-audit.rs

Audit event model and evidence pipeline for Atto Holdings.

## Mission and scope

Preserve attributable, tamper-evident events without logging sensitive payloads. These are target capabilities, not a claim of current implementation.

## Repository relationships

- [ah-ledger.rs](https://github.com/atto-holdings/ah-ledger.rs)
- [ah-identity.rs](https://github.com/atto-holdings/ah-identity.rs)
- [ah-security.rs](https://github.com/atto-holdings/ah-security.rs)
- [ah-compliance.rs](https://github.com/atto-holdings/ah-compliance.rs)

Organization policy: [.github](https://github.com/atto-holdings/.github). Architecture: [atto-holdings-docs](https://github.com/atto-holdings/atto-holdings-docs). These links describe intended boundaries, not necessarily existing Cargo dependencies.

## Engineering and verification

Rust 2024; no Python source, scripts or tooling. For initialized Cargo projects: `cargo fmt --all -- --check`, `cargo clippy --all-targets --all-features -- -D warnings`, `cargo test --all-targets --all-features`. Add boundary, invariant, failure and cross-repository contract tests.

## Current implementation (December 3, 2026)

Checked monotonic sequence admission, rejecting gaps, replay and overflow; no durable audit store yet. The Rust 2024 crate, committed lockfile and local CI are on `main` via [PR #1](https://github.com/atto-holdings/ah-audit.rs/pull/1). The exact PR head passed the tracked Python-artifact check, Rust formatting, Clippy and locked debug/release tests before merge. This is an initial simulation-only primitive; it does not implement the entire mission or prove production readiness.

## Readiness

Development only. Use synthetic data and simulated funds; no production, custody, licensing or regulated-service claims until independently approved.

## Ownership and integration boundaries

Owns evidence records and tamper-evident audit integrity; ledger supplies posting references; identity and authorization supply actor context; compliance and reconciliation consume audit evidence.

## Implementation baseline and next milestones

Design target: audit evidence, not a substitute for the accounting journal.

Define append-only event schema, integrity chains, access and retention policy; test tampering, truncation and redaction.

Keep the status and links current when a contract or milestone changes. All examples and tests must use synthetic data; no live financial operations.

## Engineering context and integration contract

**Layer:** Evidence and accountability. Identity provides actor identity; ledger and authorization supply fact references; compliance and reconciliation consume evidence.

### Representative scenario

A correction references the original event rather than replacing historical evidence.

### Next acceptance gate

Test integrity, truncation detection, disclosure minimization and retention.

### Contribution and evidence

Keep the existing current-status section accurate. Review the [engineering charter](https://github.com/atto-holdings/.github/blob/main/AGENTS.md), [group architecture](https://github.com/atto-holdings/atto-holdings-docs) and [production gates](https://github.com/atto-holdings/ah-holdings/blob/main/PRODUCTION-GATES.md). This scenario is a target, not an assertion that it executes today. Changes must preserve privacy, explicit authorization and synthetic-only operation. No Python.

## Cross-organization finance collaboration

- **Design peer:** [atto-xo-recommendation-ledger.rs](https://github.com/atto-xo/atto-xo-recommendation-ledger.rs). Compare append-only evidence, lineage, corrections and correlation IDs; distinguish accounting from model decisions.
- **Local integration:** Use the related repositories and ownership boundaries above as planned contracts, not as proof of existing imports.
- **[Questor Ledger](https://github.com/questor-ledger):** candidate for a design comparison; inventory and interfaces remain unverified.
- **Evidence:** Exchange reviewed synthetic fixtures and versioned contracts only, with source revisions, negative cases and executed results. Do not exchange customer records, secrets, licensed feeds or balance access. Collaboration is proposed, not implemented or production-qualified.
