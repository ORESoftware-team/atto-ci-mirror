# ah-cards.rs

Card payment domain and processor interfaces for Atto Holdings.

## Mission and scope

Model authorization, capture, reversal and disputes; do not store raw card data. These are target capabilities, not a claim of current implementation.

## Repository relationships

- [ah-pay.rs](https://github.com/atto-holdings/ah-pay.rs)
- [ah-payment-rails.rs](https://github.com/atto-holdings/ah-payment-rails.rs)
- [ah-fraud-detection.rs](https://github.com/atto-holdings/ah-fraud-detection.rs)
- [ah-settlement.rs](https://github.com/atto-holdings/ah-settlement.rs)

Organization policy: [.github](https://github.com/atto-holdings/.github). Architecture: [atto-holdings-docs](https://github.com/atto-holdings/atto-holdings-docs). These links describe intended boundaries, not necessarily existing Cargo dependencies.

## Engineering and verification

Rust 2024; no Python source, scripts or tooling. For initialized Cargo projects: `cargo fmt --all -- --check`, `cargo clippy --all-targets --all-features -- -D warnings`, `cargo test --all-targets --all-features`. Add boundary, invariant, failure and cross-repository contract tests.

## Current implementation (December 3, 2026)

Card request, authorization, capture, decline and reversal lifecycle rules; no processor integration. The Rust 2024 crate, committed lockfile and local CI are on `main` via [PR #1](https://github.com/atto-holdings/ah-cards.rs/pull/1). The exact PR head passed the tracked Python-artifact check, Rust formatting, Clippy and locked debug/release tests before merge. This is an initial simulation-only primitive; it does not implement the entire mission or prove production readiness.

## Readiness

Development only. Use synthetic data and simulated funds; no production, custody, licensing or regulated-service claims until independently approved.

## Ownership and integration boundaries

Owns debit/credit card lifecycle and tokenized issuer interface; Pay handles payment intents, authorization applies spend policy, settlement and reconciliation handle issuer events; Bank partners supply regulated issuer relationships.

## Implementation baseline and next milestones

Design target: card simulation only; no PANs, CVVs, live issuer credentials or actual cards.

Model virtual card states, synthetic authorization/capture/reversal, explicit debit versus credit exposure, tokenized references and PCI scope review.

Keep the status and links current when a contract or milestone changes. All examples and tests must use synthetic data; no live financial operations.

## Engineering context and integration contract

**Layer:** Card product rules. Authorization and ledger own spending decisions and holds; Atto cards owns lifecycle; partner adapters handle issuer boundary.

### Representative scenario

A synthetic authorization for 100 units permits capture of 60 and release of 40, never capture of 101.

### Next acceptance gate

Model holds, captures, reversals and expiration with checked amounts and durable operation identities.

### Contribution and evidence

Keep the existing current-status section accurate. Review the [engineering charter](https://github.com/atto-holdings/.github/blob/main/AGENTS.md), [group architecture](https://github.com/atto-holdings/atto-holdings-docs) and [production gates](https://github.com/atto-holdings/ah-holdings/blob/main/PRODUCTION-GATES.md). This scenario is a target, not an assertion that it executes today. Changes must preserve privacy, explicit authorization and synthetic-only operation. No Python.

## Cross-organization finance collaboration

- **Design peer:** [atto-xo-order-management.rs](https://github.com/atto-xo/atto-xo-order-management.rs). Compare authorization lifecycle, reversals and idempotency, using only synthetic transactions.
- **Local integration:** Use the related repositories and ownership boundaries above as planned contracts, not as proof of existing imports.
- **[Questor Ledger](https://github.com/questor-ledger):** candidate for a design comparison; inventory and interfaces remain unverified.
- **Evidence:** Exchange reviewed synthetic fixtures and versioned contracts only, with source revisions, negative cases and executed results. Do not exchange customer records, secrets, licensed feeds or balance access. Collaboration is proposed, not implemented or production-qualified.
