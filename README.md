# ah-bank-treasury.rs

Treasury and liquidity domain for Atto Holdings.

## Mission and scope

Model cash positions, liquidity limits and settlement obligations with checked arithmetic. These are target capabilities, not a claim of current implementation.

## Repository relationships

- [ah-ledger.rs](https://github.com/atto-holdings/ah-ledger.rs)
- [ah-settlement.rs](https://github.com/atto-holdings/ah-settlement.rs)
- [ah-bank-partners.rs](https://github.com/atto-holdings/ah-bank-partners.rs)
- [ah-financial-core.rs](https://github.com/atto-holdings/ah-financial-core.rs)

Organization policy: [.github](https://github.com/atto-holdings/.github). Architecture: [atto-holdings-docs](https://github.com/atto-holdings/atto-holdings-docs). These links describe intended boundaries, not necessarily existing Cargo dependencies.

## Engineering and verification

Rust 2024; no Python source, scripts or tooling. For initialized Cargo projects: `cargo fmt --all -- --check`, `cargo clippy --all-targets --all-features -- -D warnings`, `cargo test --all-targets --all-features`. Add boundary, invariant, failure and cross-repository contract tests.

## Current implementation (December 3, 2026)

Checked liquidity headroom, rejecting negative cash/reserves and obligations exceeding cash. The Rust 2024 crate, committed lockfile and local CI are on `main` via [PR #1](https://github.com/atto-holdings/ah-bank-treasury.rs/pull/1). The exact PR head passed the tracked Python-artifact check, Rust formatting, Clippy and locked debug/release tests before merge. This is an initial simulation-only primitive; it does not implement the entire mission or prove production readiness.

## Readiness

Development only. Use synthetic data and simulated funds; no production, custody, licensing or regulated-service claims until independently approved.

## Ownership and integration boundaries

Owns liquidity and funding exposure; ledger and reconciliation supply verified accounting data; settlement and partners supply external obligations. Treasury cannot fabricate ledger balances.

## Implementation baseline and next milestones

Design target: treasury simulation and risk reporting.

Model liquidity buckets, cash-flow forecasts, reserve scenarios and stress tests using synthetic balances.

Keep the status and links current when a contract or milestone changes. All examples and tests must use synthetic data; no live financial operations.

## Engineering context and integration contract

**Layer:** Treasury calculations. Ledger and reconciliation supply accounting facts; settlement and partners supply obligations; Atto treasury manages ongoing monitoring.

### Representative scenario

Stress a synthetic liquidity position against delayed settlements and distinguish projected from available cash.

### Next acceptance gate

Checked cash-flow models, reserve scenarios and reproducible stress tests.

### Contribution and evidence

Keep the existing current-status section accurate. Review the [engineering charter](https://github.com/atto-holdings/.github/blob/main/AGENTS.md), [group architecture](https://github.com/atto-holdings/atto-holdings-docs) and [production gates](https://github.com/atto-holdings/ah-holdings/blob/main/PRODUCTION-GATES.md). This scenario is a target, not an assertion that it executes today. Changes must preserve privacy, explicit authorization and synthetic-only operation. No Python.

## Cross-organization finance collaboration

- **Design peer:** [atto-xo-optimizer.rs](https://github.com/atto-xo/atto-xo-optimizer.rs). Compare constrained allocation, liquidity scenarios and independent feasibility checks.
- **Local integration:** Use the related repositories and ownership boundaries above as planned contracts, not as proof of existing imports.
- **[Questor Ledger](https://github.com/questor-ledger):** candidate for a design comparison; inventory and interfaces remain unverified.
- **Evidence:** Exchange reviewed synthetic fixtures and versioned contracts only, with source revisions, negative cases and executed results. Do not exchange customer records, secrets, licensed feeds or balance access. Collaboration is proposed, not implemented or production-qualified.
