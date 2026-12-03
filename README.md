# ah-reconciliation.rs

Independent reconciliation of internal and external records for Atto Holdings.

## Mission and scope

Detect discrepancies, duplicates and unmatched postings; preserve investigation evidence. These are target capabilities, not a claim of current implementation.

## Repository relationships

- [ah-ledger.rs](https://github.com/atto-holdings/ah-ledger.rs)
- [ah-settlement.rs](https://github.com/atto-holdings/ah-settlement.rs)
- [ah-bank-partners.rs](https://github.com/atto-holdings/ah-bank-partners.rs)
- [ah-audit.rs](https://github.com/atto-holdings/ah-audit.rs)

Organization policy: [.github](https://github.com/atto-holdings/.github). Architecture: [atto-holdings-docs](https://github.com/atto-holdings/atto-holdings-docs). These links describe intended boundaries, not necessarily existing Cargo dependencies.

## Engineering and verification

Rust 2024; no Python source, scripts or tooling. For initialized Cargo projects: `cargo fmt --all -- --check`, `cargo clippy --all-targets --all-features -- -D warnings`, `cargo test --all-targets --all-features`. Add boundary, invariant, failure and cross-repository contract tests.

## Current implementation (December 3, 2026)

The default branch has a repository mission and architectural scope. The root `Cargo.toml` and standard `.github/workflows/ci.yml` were not found on `main` during the coverage audit. The capabilities above are planned, not verified working features. Next milestone: initialize the Rust 2024 crate, add domain-specific tests and wire verified CI.

## Readiness

Development only. Use synthetic data and simulated funds; no production, custody, licensing or regulated-service claims until independently approved.

## Ownership and integration boundaries

Compares ledger facts against independently obtained settlement, partner and blockchain records; audit stores findings; treasury and product operators resolve exceptions. It must not silently adjust balances.

## Implementation baseline and next milestones

Design target: read-only comparison and controlled correction proposals.

Define immutable input snapshots, matching rules and discrepancy classifications; produce proposed correction entries and verify conservation and repeatability.

Keep the status and links current when a contract or milestone changes. All examples and tests must use synthetic data; no live financial operations.
