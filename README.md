# ah-payment-rails.rs

Payment rail abstraction and sandbox adapters for Atto Holdings.

## Mission and scope

Normalize rail capabilities, statuses, retry semantics and external references without pretending settlement is final. These are target capabilities, not a claim of current implementation.

## Repository relationships

- [ah-pay.rs](https://github.com/atto-holdings/ah-pay.rs)
- [ah-bank-partners.rs](https://github.com/atto-holdings/ah-bank-partners.rs)
- [ah-settlement.rs](https://github.com/atto-holdings/ah-settlement.rs)
- [ah-platform-sandbox.rs](https://github.com/atto-holdings/ah-platform-sandbox.rs)

Organization policy: [.github](https://github.com/atto-holdings/.github). Architecture: [atto-holdings-docs](https://github.com/atto-holdings/atto-holdings-docs). These links describe intended boundaries, not necessarily existing Cargo dependencies.

## Engineering and verification

Rust 2024; no Python source, scripts or tooling. For initialized Cargo projects: `cargo fmt --all -- --check`, `cargo clippy --all-targets --all-features -- -D warnings`, `cargo test --all-targets --all-features`. Add boundary, invariant, failure and cross-repository contract tests.

## Current implementation (December 3, 2026)

Rail submission lifecycle separating unknown transport outcome from accepted/rejected. The Rust 2024 crate, committed lockfile and local CI are on `main` via [PR #1](https://github.com/atto-holdings/ah-payment-rails.rs/pull/1). The exact PR head passed the tracked Python-artifact check, Rust formatting, Clippy and locked debug/release tests before merge. This is an initial simulation-only primitive; it does not implement the entire mission or prove production readiness.

## Readiness

Development only. Use synthetic data and simulated funds; no production, custody, licensing or regulated-service claims until independently approved.

## Ownership and integration boundaries

Owns provider adapter contracts for payment execution and status; Pay and settlement consume adapters; reconciliation validates external confirmations against ledger. No adapter may mutate balances directly.

## Implementation baseline and next milestones

Design target: simulated rail adapters and failure injection.

Build mock rails with deterministic timeouts, duplicate callbacks, ambiguous outcomes and reversals; require partner approval for real connections.

Keep the status and links current when a contract or milestone changes. All examples and tests must use synthetic data; no live financial operations.
