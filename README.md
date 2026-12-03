# ah-wealth-risk.rs

Portfolio risk and exposure measurement for Atto Holdings.

## Mission and scope

Define scenario, concentration and exposure checks with documented assumptions and synthetic test cases. These are target capabilities, not a claim of current implementation.

## Repository relationships

- [ah-portfolio.rs](https://github.com/atto-holdings/ah-portfolio.rs)
- [ah-assets.rs](https://github.com/atto-holdings/ah-assets.rs)
- [ah-credit-risk.rs](https://github.com/atto-holdings/ah-credit-risk.rs)
- [ah-wealth.rs](https://github.com/atto-holdings/ah-wealth.rs)

Organization policy: [.github](https://github.com/atto-holdings/.github). Architecture: [atto-holdings-docs](https://github.com/atto-holdings/atto-holdings-docs). These links describe intended boundaries, not necessarily existing Cargo dependencies.

## Engineering and verification

Rust 2024; no Python source, scripts or tooling. For initialized Cargo projects: `cargo fmt --all -- --check`, `cargo clippy --all-targets --all-features -- -D warnings`, `cargo test --all-targets --all-features`. Add boundary, invariant, failure and cross-repository contract tests.

## Current implementation (December 3, 2026)

Basis-point concentration check with invalid inputs and overflow failing closed. The Rust 2024 crate, committed lockfile and local CI are on `main` via [PR #1](https://github.com/atto-holdings/ah-wealth-risk.rs/pull/1). The exact PR head passed the tracked Python-artifact check, Rust formatting, Clippy and locked debug/release tests before merge. This is an initial simulation-only primitive; it does not implement the entire mission or prove production readiness.

## Readiness

Development only. Use synthetic data and simulated funds; no production, custody, licensing or regulated-service claims until independently approved.

## Ownership and integration boundaries

Owns concentration and exposure analytics; portfolio supplies positions and valuation, FX supplies currency conversion, credit risk supplies relevant credit exposures; Wealth presents transparent risk indicators.

## Implementation baseline and next milestones

Design target: portfolio risk analytics, not investment recommendations.

Model synthetic currency, jurisdiction, provider and instrument concentration; test missing data and stress scenarios; document assumptions and no advice claims.

Keep the status and links current when a contract or milestone changes. All examples and tests must use synthetic data; no live financial operations.

## Engineering context and integration contract

**Layer:** Portfolio risk. Portfolio and FX supply exposures; Wealth and Atto portfolio consume scenario results.

### Representative scenario

A stale valuation or unknown jurisdiction is reported as incomplete risk evidence, not zero exposure.

### Next acceptance gate

Define concentration, stress and missing-data tests with explicit assumptions.

### Contribution and evidence

Keep the existing current-status section accurate. Review the [engineering charter](https://github.com/atto-holdings/.github/blob/main/AGENTS.md), [group architecture](https://github.com/atto-holdings/atto-holdings-docs) and [production gates](https://github.com/atto-holdings/ah-holdings/blob/main/PRODUCTION-GATES.md). This scenario is a target, not an assertion that it executes today. Changes must preserve privacy, explicit authorization and synthetic-only operation. No Python.

## Cross-organization finance collaboration

- **Design peer:** [atto-xo-risk-engine.rs](https://github.com/atto-xo/atto-xo-risk-engine.rs). Compare stress, stale prices, independent vetoes and uncertainty using synthetic portfolios.
- **Local integration:** Use the related repositories and ownership boundaries above as planned contracts, not as proof of existing imports.
- **[Questor Ledger](https://github.com/questor-ledger):** candidate for a design comparison; inventory and interfaces remain unverified.
- **Evidence:** Exchange reviewed synthetic fixtures and versioned contracts only, with source revisions, negative cases and executed results. Do not exchange customer records, secrets, licensed feeds or balance access. Collaboration is proposed, not implemented or production-qualified.
