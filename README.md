# ah-bank-partners.rs

Banking partner integration boundary for Atto Holdings.

## Mission and scope

Normalize partner interfaces and sandbox adapters; reconcile external reports and handle retries. These are target capabilities, not a claim of current implementation.

## Repository relationships

- [ah-bank.rs](https://github.com/atto-holdings/ah-bank.rs)
- [ah-payment-rails.rs](https://github.com/atto-holdings/ah-payment-rails.rs)
- [ah-reconciliation.rs](https://github.com/atto-holdings/ah-reconciliation.rs)
- [ah-contracts.rs](https://github.com/atto-holdings/ah-contracts.rs)

Organization policy: [.github](https://github.com/atto-holdings/.github). Architecture: [atto-holdings-docs](https://github.com/atto-holdings/atto-holdings-docs). These links describe intended boundaries, not necessarily existing Cargo dependencies.

## Engineering and verification

Rust 2024; no Python source, scripts or tooling. For initialized Cargo projects: `cargo fmt --all -- --check`, `cargo clippy --all-targets --all-features -- -D warnings`, `cargo test --all-targets --all-features`. Add boundary, invariant, failure and cross-repository contract tests.

## Current implementation (December 3, 2026)

Sandbox partner capability model that denies live rails and account creation. The Rust 2024 crate, committed lockfile and local CI are on `main` via [PR #1](https://github.com/atto-holdings/ah-bank-partners.rs/pull/1). The exact PR head passed the tracked Python-artifact check, Rust formatting, Clippy and locked debug/release tests before merge. This is an initial simulation-only primitive; it does not implement the entire mission or prove production readiness.

## Readiness

Development only. Use synthetic data and simulated funds; no production, custody, licensing or regulated-service claims until independently approved.

## Ownership and integration boundaries

Adapter boundary between Bank and future licensed banking providers; settlement and reconciliation consume external confirmations; contracts normalize provider errors.

## Implementation baseline and next milestones

Design target: no live partner integration or account opening.

Define mock partner interface, idempotency, timeouts, credential isolation, and failure tests; require licensed partner approval before live connections.

Keep the status and links current when a contract or milestone changes. All examples and tests must use synthetic data; no live financial operations.

## Engineering context and integration contract

**Layer:** Licensed-provider adapter boundary. Bank and settlement consume normalized partner responses; reconciliation verifies externally observed facts.

### Representative scenario

A partner times out after accepting a request; preserve uncertainty and reconcile before retrying.

### Next acceptance gate

Mock adapters, stable operation keys, timeout/failure tests; no live credentials.

### Contribution and evidence

Keep the existing current-status section accurate. Review the [engineering charter](https://github.com/atto-holdings/.github/blob/main/AGENTS.md), [group architecture](https://github.com/atto-holdings/atto-holdings-docs) and [production gates](https://github.com/atto-holdings/ah-holdings/blob/main/PRODUCTION-GATES.md). This scenario is a target, not an assertion that it executes today. Changes must preserve privacy, explicit authorization and synthetic-only operation. No Python.

## Cross-organization finance collaboration

- **Design peer:** [atto-xo-broker-connectors.rs](https://github.com/atto-xo/atto-xo-broker-connectors.rs). Compare external adapter contracts, uncertain outcomes and reconciliation.
- **Local integration:** Use the related repositories and ownership boundaries above as planned contracts, not as proof of existing imports.
- **[Questor Ledger](https://github.com/questor-ledger):** candidate for a design comparison; inventory and interfaces remain unverified.
- **Evidence:** Exchange reviewed synthetic fixtures and versioned contracts only, with source revisions, negative cases and executed results. Do not exchange customer records, secrets, licensed feeds or balance access. Collaboration is proposed, not implemented or production-qualified.
