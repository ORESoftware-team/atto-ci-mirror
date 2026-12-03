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

## Engineering context and integration contract

**Layer:** Invoice domain. Financial core calculates line totals; merchants issue invoices; Pay and ledger record receipts.

### Representative scenario

A 100-unit invoice receives two distinct partial payments of 40 and 60; duplicate receipt leaves it paid once.

### Next acceptance gate

Implement invoice state, explicit rounding, partial allocations and correction tests.

### Contribution and evidence

Keep the existing current-status section accurate. Review the [engineering charter](https://github.com/atto-holdings/.github/blob/main/AGENTS.md), [group architecture](https://github.com/atto-holdings/atto-holdings-docs) and [production gates](https://github.com/atto-holdings/ah-holdings/blob/main/PRODUCTION-GATES.md). This scenario is a target, not an assertion that it executes today. Changes must preserve privacy, explicit authorization and synthetic-only operation. No Python.

## Cross-organization finance collaboration

- **Design peer:** [atto-xo-accounting-ledger.rs](https://github.com/atto-xo/atto-xo-accounting-ledger.rs). Compare exact amounts, immutable correction history and payment reconciliation.
- **Local integration:** Use the related repositories and ownership boundaries above as planned contracts, not as proof of existing imports.
- **[Questor Ledger](https://github.com/questor-ledger):** candidate for a design comparison; inventory and interfaces remain unverified.
- **Evidence:** Exchange reviewed synthetic fixtures and versioned contracts only, with source revisions, negative cases and executed results. Do not exchange customer records, secrets, licensed feeds or balance access. Collaboration is proposed, not implemented or production-qualified.
