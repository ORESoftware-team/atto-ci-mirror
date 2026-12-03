# ah-private-credit.rs

Private-credit investment domain for Atto Holdings.

## Mission and scope

Model credit instruments, exposures and contractual cash flows; distinguish projections from realized returns. These are target capabilities, not a claim of current implementation.

## Repository relationships

- [ah-lending.rs](https://github.com/atto-holdings/ah-lending.rs)
- [ah-credit-risk.rs](https://github.com/atto-holdings/ah-credit-risk.rs)
- [ah-investments.rs](https://github.com/atto-holdings/ah-investments.rs)
- [ah-ledger.rs](https://github.com/atto-holdings/ah-ledger.rs)

Organization policy: [.github](https://github.com/atto-holdings/.github). Architecture: [atto-holdings-docs](https://github.com/atto-holdings/atto-holdings-docs). These links describe intended boundaries, not necessarily existing Cargo dependencies.

## Engineering and verification

Rust 2024; no Python source, scripts or tooling. For initialized Cargo projects: `cargo fmt --all -- --check`, `cargo clippy --all-targets --all-features -- -D warnings`, `cargo test --all-targets --all-features`. Add boundary, invariant, failure and cross-repository contract tests.

## Current implementation (December 3, 2026)

Private credit review lifecycle with simulation approval, not funding. The Rust 2024 crate, committed lockfile and local CI are on `main` via [PR #1](https://github.com/atto-holdings/ah-private-credit.rs/pull/1). The exact PR head passed the tracked Python-artifact check, Rust formatting, Clippy and locked debug/release tests before merge. This is an initial simulation-only primitive; it does not implement the entire mission or prove production readiness.

## Readiness

Development only. Use synthetic data and simulated funds; no production, custody, licensing or regulated-service claims until independently approved.

## Ownership and integration boundaries

Owns segregated investor-funded lending portfolio models; lending supplies loan cash flows, credit risk supplies stress estimates, ledger records entity-specific accounting, Wealth may eventually present approved investments.

## Implementation baseline and next milestones

Design target: simulated fund accounting, not deposit-funded speculation or an investment solicitation.

Model synthetic investor commitments, exposures and distributions; test liquidity, default and segregation scenarios; require legal and investment approval for any offering.

Keep the status and links current when a contract or milestone changes. All examples and tests must use synthetic data; no live financial operations.

## Engineering context and integration contract

**Layer:** Segregated credit portfolio. Lending supplies cash flows; risk supplies scenario estimates; ledger owns separate entity books.

### Representative scenario

A simulated default changes expected distributions without borrowing from customer deposit balances.

### Next acceptance gate

Model funding, repayment allocation and liquidity stress; require legal gates before any offering.

### Contribution and evidence

Keep the existing current-status section accurate. Review the [engineering charter](https://github.com/atto-holdings/.github/blob/main/AGENTS.md), [group architecture](https://github.com/atto-holdings/atto-holdings-docs) and [production gates](https://github.com/atto-holdings/ah-holdings/blob/main/PRODUCTION-GATES.md). This scenario is a target, not an assertion that it executes today. Changes must preserve privacy, explicit authorization and synthetic-only operation. No Python.

## Cross-organization finance collaboration

- **Design peer:** [atto-xo-risk-engine.rs](https://github.com/atto-xo/atto-xo-risk-engine.rs). Compare stress scenarios, concentration limits and traceable valuation assumptions.
- **Local integration:** Use the related repositories and ownership boundaries above as planned contracts, not as proof of existing imports.
- **[Questor Ledger](https://github.com/questor-ledger):** candidate for a design comparison; inventory and interfaces remain unverified.
- **Evidence:** Exchange reviewed synthetic fixtures and versioned contracts only, with source revisions, negative cases and executed results. Do not exchange customer records, secrets, licensed feeds or balance access. Collaboration is proposed, not implemented or production-qualified.
