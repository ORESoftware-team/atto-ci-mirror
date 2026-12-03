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
