# ah-equity.rs

Equity instrument and ownership domain for Atto Holdings.

## Mission and scope

Model instrument identity, issuance events and ownership changes without conflating equity with cash balances. These are target capabilities, not a claim of current implementation.

## Repository relationships

- [ah-cap-table.rs](https://github.com/atto-holdings/ah-cap-table.rs)
- [ah-assets.rs](https://github.com/atto-holdings/ah-assets.rs)
- [ah-contracts.rs](https://github.com/atto-holdings/ah-contracts.rs)
- [ah-audit.rs](https://github.com/atto-holdings/ah-audit.rs)

Organization policy: [.github](https://github.com/atto-holdings/.github). Architecture: [atto-holdings-docs](https://github.com/atto-holdings/atto-holdings-docs). These links describe intended boundaries, not necessarily existing Cargo dependencies.

## Engineering and verification

Rust 2024; no Python source, scripts or tooling. For initialized Cargo projects: `cargo fmt --all -- --check`, `cargo clippy --all-targets --all-features -- -D warnings`, `cargo test --all-targets --all-features`. Add boundary, invariant, failure and cross-repository contract tests.

## Current implementation (December 3, 2026)

Proposed, reviewed, recorded and cancelled simulation lifecycle; no legal issuance. The Rust 2024 crate, committed lockfile and local CI are on `main` via [PR #1](https://github.com/atto-holdings/ah-equity.rs/pull/1). The exact PR head passed the tracked Python-artifact check, Rust formatting, Clippy and locked debug/release tests before merge. This is an initial simulation-only primitive; it does not implement the entire mission or prove production readiness.

## Readiness

Development only. Use synthetic data and simulated funds; no production, custody, licensing or regulated-service claims until independently approved.

## Ownership and integration boundaries

Owns equity and warrant terms; cap-table owns aggregate reservations and ownership tracking; lending enforces the loan product rules; Financial coordinates agreements.

## Implementation baseline and next milestones

Design target: proposed minority participation, not issuance of securities.

Define exact basis-point/rational terms, dilution and expiry semantics, affiliate attribution and reservation integration; test the 100 bps ceiling.

Keep the status and links current when a contract or milestone changes. All examples and tests must use synthetic data; no live financial operations.

## Engineering context and integration contract

**Layer:** Equity terms and invariants. Cap table owns reservations; lending uses eligibility checks; Atto equity coordinates company workflows.

### Representative scenario

Reject a 50 bps commitment if 60 bps is already reserved across affiliates.

### Next acceptance gate

Define fully diluted denominator, exact rational terms, expiry and atomic cap checks.

### Contribution and evidence

Keep the existing current-status section accurate. Review the [engineering charter](https://github.com/atto-holdings/.github/blob/main/AGENTS.md), [group architecture](https://github.com/atto-holdings/atto-holdings-docs) and [production gates](https://github.com/atto-holdings/ah-holdings/blob/main/PRODUCTION-GATES.md). This scenario is a target, not an assertion that it executes today. Changes must preserve privacy, explicit authorization and synthetic-only operation. No Python.

## Cross-organization finance collaboration

- **Design peer:** [atto-xo-reference-data.rs](https://github.com/atto-xo/atto-xo-reference-data.rs). Compare instrument identity, corporate-action timestamps and quantity precision.
- **Local integration:** Use the related repositories and ownership boundaries above as planned contracts, not as proof of existing imports.
- **[Questor Ledger](https://github.com/questor-ledger):** candidate for a design comparison; inventory and interfaces remain unverified.
- **Evidence:** Exchange reviewed synthetic fixtures and versioned contracts only, with source revisions, negative cases and executed results. Do not exchange customer records, secrets, licensed feeds or balance access. Collaboration is proposed, not implemented or production-qualified.
