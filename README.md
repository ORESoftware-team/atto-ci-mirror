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

Exact single-unit reconciliation outcomes for matching, missing and mismatched records. The Rust 2024 crate, committed lockfile and local CI are on `main` via [PR #1](https://github.com/atto-holdings/ah-reconciliation.rs/pull/1). The exact PR head passed the tracked Python-artifact check, Rust formatting, Clippy and locked debug/release tests before merge. This is an initial simulation-only primitive; it does not implement the entire mission or prove production readiness.

## Readiness

Development only. Use synthetic data and simulated funds; no production, custody, licensing or regulated-service claims until independently approved.

## Ownership and integration boundaries

Compares ledger facts against independently obtained settlement, partner and blockchain records; audit stores findings; treasury and product operators resolve exceptions. It must not silently adjust balances.

## Implementation baseline and next milestones

Design target: read-only comparison and controlled correction proposals.

Define immutable input snapshots, matching rules and discrepancy classifications; produce proposed correction entries and verify conservation and repeatability.

Keep the status and links current when a contract or milestone changes. All examples and tests must use synthetic data; no live financial operations.
