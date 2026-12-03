# ah-investments.rs

Investment instruments and lifecycle for Atto Holdings.

## Mission and scope

Model orders, holdings and instrument lifecycle with explicit execution and valuation boundaries. These are target capabilities, not a claim of current implementation.

## Repository relationships

- [ah-assets.rs](https://github.com/atto-holdings/ah-assets.rs)
- [ah-portfolio.rs](https://github.com/atto-holdings/ah-portfolio.rs)
- [ah-wealth.rs](https://github.com/atto-holdings/ah-wealth.rs)
- [ah-private-credit.rs](https://github.com/atto-holdings/ah-private-credit.rs)

Organization policy: [.github](https://github.com/atto-holdings/.github). Architecture: [atto-holdings-docs](https://github.com/atto-holdings/atto-holdings-docs). These links describe intended boundaries, not necessarily existing Cargo dependencies.

## Engineering and verification

Rust 2024; no Python source, scripts or tooling. For initialized Cargo projects: `cargo fmt --all -- --check`, `cargo clippy --all-targets --all-features -- -D warnings`, `cargo test --all-targets --all-features`. Add boundary, invariant, failure and cross-repository contract tests.

## Current implementation (December 3, 2026)

Simulation order lifecycle with reviewed/simulated/cancelled states; no execution or trading. The Rust 2024 crate, committed lockfile and local CI are on `main` via [PR #1](https://github.com/atto-holdings/ah-investments.rs/pull/1). The exact PR head passed the tracked Python-artifact check, Rust formatting, Clippy and locked debug/release tests before merge. This is an initial simulation-only primitive; it does not implement the entire mission or prove production readiness.

## Readiness

Development only. Use synthetic data and simulated funds; no production, custody, licensing or regulated-service claims until independently approved.

## Ownership and integration boundaries

Owns adapter contracts for future investment providers; portfolio consumes normalized positions and valuation facts; reconciliation compares external and internal records; Wealth orchestrates approved displays.

## Implementation baseline and next milestones

Design target: no trading, securities custody or investment solicitation.

Implement mock provider, instrument mapping, corporate action events and stale-data tests; require licensing and partner approval before execution.

Keep the status and links current when a contract or milestone changes. All examples and tests must use synthetic data; no live financial operations.

## Engineering context and integration contract

**Layer:** Investment provider interfaces. Assets define instruments; portfolio and order management consume normalized records; reconciliation checks provider facts.

### Representative scenario

A partial fill and cancellation arrive out of order: retain authoritative fill evidence.

### Next acceptance gate

Define simulated provider contracts, normalized events and explicit no-live-trading defaults.

### Contribution and evidence

Keep the existing current-status section accurate. Review the [engineering charter](https://github.com/atto-holdings/.github/blob/main/AGENTS.md), [group architecture](https://github.com/atto-holdings/atto-holdings-docs) and [production gates](https://github.com/atto-holdings/ah-holdings/blob/main/PRODUCTION-GATES.md). This scenario is a target, not an assertion that it executes today. Changes must preserve privacy, explicit authorization and synthetic-only operation. No Python.

## Cross-organization finance collaboration

- **Design peer:** [atto-xo-trade-ranking.rs](https://github.com/atto-xo/atto-xo-trade-ranking.rs). Compare risk-screened candidates, uncertainty disclosures and authorization boundaries.
- **Local integration:** Use the related repositories and ownership boundaries above as planned contracts, not as proof of existing imports.
- **[Questor Ledger](https://github.com/questor-ledger):** candidate for a design comparison; inventory and interfaces remain unverified.
- **Evidence:** Exchange reviewed synthetic fixtures and versioned contracts only, with source revisions, negative cases and executed results. Do not exchange customer records, secrets, licensed feeds or balance access. Collaboration is proposed, not implemented or production-qualified.
