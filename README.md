# ah-invoicing.rs

Invoice and payment-request domain for Atto Holdings.

## Mission and scope

Model line items, amounts, due dates and payment allocation with checked arithmetic. These are target capabilities, not a claim of current implementation.

## Repository relationships

- [ah-merchant.rs](https://github.com/atto-holdings/ah-merchant.rs)
- [ah-pay.rs](https://github.com/atto-holdings/ah-pay.rs)
- [ah-financial-core.rs](https://github.com/atto-holdings/ah-financial-core.rs)
- [ah-ledger.rs](https://github.com/atto-holdings/ah-ledger.rs)

Organization policy: [.github](https://github.com/atto-holdings/.github). Architecture: [atto-holdings-docs](https://github.com/atto-holdings/atto-holdings-docs). These links describe intended boundaries, not necessarily existing Cargo dependencies.

## Engineering and verification

Rust 2024; no Python source, scripts or tooling. For initialized Cargo projects: `cargo fmt --all -- --check`, `cargo clippy --all-targets --all-features -- -D warnings`, `cargo test --all-targets --all-features`. Add boundary, invariant, failure and cross-repository contract tests.

## Current implementation (December 3, 2026)

Invoice draft, issuance, part-payment, payment and void lifecycle; no allocation engine. The Rust 2024 crate, committed lockfile and local CI are on `main` via [PR #1](https://github.com/atto-holdings/ah-invoicing.rs/pull/1). The exact PR head passed the tracked Python-artifact check, Rust formatting, Clippy and locked debug/release tests before merge. This is an initial simulation-only primitive; it does not implement the entire mission or prove production readiness.

## Readiness

Development only. Use synthetic data and simulated funds; no production, custody, licensing or regulated-service claims until independently approved.

## Ownership and integration boundaries

Owns invoice and line-item lifecycle; core/FX calculate exact totals, merchant and Financial consume invoices, Pay handles collection, ledger records accounting facts.

## Implementation baseline and next milestones

Design target: synthetic invoices, not tax/legal advice or live collections.

Implement checked line totals, currency validation, state changes and partial settlement allocation; test rounding and duplicate receipts.

Keep the status and links current when a contract or milestone changes. All examples and tests must use synthetic data; no live financial operations.
