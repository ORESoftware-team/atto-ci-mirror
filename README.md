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

The default branch has a repository mission and architectural scope. The root `Cargo.toml` and standard `.github/workflows/ci.yml` were not found on `main` during the coverage audit. The capabilities above are planned, not verified working features. Next milestone: initialize the Rust 2024 crate, add domain-specific tests and wire verified CI.

## Readiness

Development only. Use synthetic data and simulated funds; no production, custody, licensing or regulated-service claims until independently approved.

## Ownership and integration boundaries

Owns invoice and line-item lifecycle; core/FX calculate exact totals, merchant and Financial consume invoices, Pay handles collection, ledger records accounting facts.

## Implementation baseline and next milestones

Design target: synthetic invoices, not tax/legal advice or live collections.

Implement checked line totals, currency validation, state changes and partial settlement allocation; test rounding and duplicate receipts.

Keep the status and links current when a contract or milestone changes. All examples and tests must use synthetic data; no live financial operations.
