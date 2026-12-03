# ah-bank.rs

Banking domain orchestration for Atto Holdings.

## Mission and scope

Coordinate accounts, ledger postings and simulated banking operations; do not assume banking authorization. These are target capabilities, not a claim of current implementation.

## Repository relationships

- [ah-accounts.rs](https://github.com/atto-holdings/ah-accounts.rs)
- [ah-ledger.rs](https://github.com/atto-holdings/ah-ledger.rs)
- [ah-bank-api.rs](https://github.com/atto-holdings/ah-bank-api.rs)
- [ah-platform-sandbox.rs](https://github.com/atto-holdings/ah-platform-sandbox.rs)

Organization policy: [.github](https://github.com/atto-holdings/.github). Architecture: [atto-holdings-docs](https://github.com/atto-holdings/atto-holdings-docs). These links describe intended boundaries, not necessarily existing Cargo dependencies.

## Engineering and verification

Rust 2024; no Python source, scripts or tooling. For initialized Cargo projects: `cargo fmt --all -- --check`, `cargo clippy --all-targets --all-features -- -D warnings`, `cargo test --all-targets --all-features`. Add boundary, invariant, failure and cross-repository contract tests.

## Current implementation (December 3, 2026)

Simulation-only bank capability model explicitly denying live deposits and withdrawals. The Rust 2024 crate, committed lockfile and local CI are on `main` via [PR #1](https://github.com/atto-holdings/ah-bank.rs/pull/1). The exact PR head passed the tracked Python-artifact check, Rust formatting, Clippy and locked debug/release tests before merge. This is an initial simulation-only primitive; it does not implement the entire mission or prove production readiness.

## Readiness

Development only. Use synthetic data and simulated funds; no production, custody, licensing or regulated-service claims until independently approved.

## Ownership and integration boundaries

Orchestrates digital account workflows on accounts, ledger, transactions, treasury and partner adapters; API/web expose approved capabilities; Pay handles payment-specific orchestration.

## Implementation baseline and next milestones

Design target: digital banking software; no license, deposits or live service implied.

Implement simulation-only account opening and transfers, entity-qualified policies, reconciliation and explicit disabled live capabilities.

Keep the status and links current when a contract or milestone changes. All examples and tests must use synthetic data; no live financial operations.

## Engineering context and integration contract

**Layer:** Bank product orchestration. Accounts, transactions, treasury and partner adapters supply domain services; Atto bank operations owns long-lived workflows.

### Representative scenario

Synthetic account opening succeeds only when entity and policy permit it; no live deposit endpoint exists.

### Next acceptance gate

Integrate simulated account and transfer services with explicit disabled live capabilities.

### Contribution and evidence

Keep the existing current-status section accurate. Review the [engineering charter](https://github.com/atto-holdings/.github/blob/main/AGENTS.md), [group architecture](https://github.com/atto-holdings/atto-holdings-docs) and [production gates](https://github.com/atto-holdings/ah-holdings/blob/main/PRODUCTION-GATES.md). This scenario is a target, not an assertion that it executes today. Changes must preserve privacy, explicit authorization and synthetic-only operation. No Python.

## Cross-organization finance collaboration

- **Design peer:** [atto-xo-paper-trading.rs](https://github.com/atto-xo/atto-xo-paper-trading.rs). Compare segregated cash, explicit simulation and reconciliation; banking accounts are not research portfolios.
- **Local integration:** Use the related repositories and ownership boundaries above as planned contracts, not as proof of existing imports.
- **[Questor Ledger](https://github.com/questor-ledger):** candidate for a design comparison; inventory and interfaces remain unverified.
- **Evidence:** Exchange reviewed synthetic fixtures and versioned contracts only, with source revisions, negative cases and executed results. Do not exchange customer records, secrets, licensed feeds or balance access. Collaboration is proposed, not implemented or production-qualified.
