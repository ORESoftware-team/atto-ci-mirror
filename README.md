# ah-ledger.rs

Double-entry accounting and journal invariants for Atto Holdings.

## Mission and scope

Require balanced postings per asset, atomic journal entries, immutable history and idempotency. These are target capabilities, not a claim of current implementation.

## Repository relationships

- [ah-financial-core.rs](https://github.com/atto-holdings/ah-financial-core.rs)
- [ah-currencies.rs](https://github.com/atto-holdings/ah-currencies.rs)
- [ah-accounts.rs](https://github.com/atto-holdings/ah-accounts.rs)
- [ah-reconciliation.rs](https://github.com/atto-holdings/ah-reconciliation.rs)

Organization policy: [.github](https://github.com/atto-holdings/.github). Architecture: [atto-holdings-docs](https://github.com/atto-holdings/atto-holdings-docs). These links describe intended boundaries, not necessarily existing Cargo dependencies.

## Engineering and verification

Rust 2024; no Python source, scripts or tooling. For initialized Cargo projects: `cargo fmt --all -- --check`, `cargo clippy --all-targets --all-features -- -D warnings`, `cargo test --all-targets --all-features`. Add boundary, invariant, failure and cross-repository contract tests.

## Current implementation (December 3, 2026)

A Rust 2024 in-memory journal with per-asset balance checks, checked amounts, staged postings and idempotency. Durable storage, typed asset identity and crash recovery remain future work.

Root Cargo manifest and local CI configuration are present on `main`. CI includes tracked Python-artifact rejection; execution and complete coverage are not established by this audit.

## Readiness

Development only. Use synthetic data and simulated funds; no production, custody, licensing or regulated-service claims until independently approved.
