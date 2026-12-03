# ah-bank-api.rs

Banking service API boundary for Atto Holdings.

## Mission and scope

Expose versioned account and transaction commands with authentication, authorization and idempotency. These are target capabilities, not a claim of current implementation.

## Repository relationships

- [ah-bank.rs](https://github.com/atto-holdings/ah-bank.rs)
- [ah-contracts.rs](https://github.com/atto-holdings/ah-contracts.rs)
- [ah-authorization.rs](https://github.com/atto-holdings/ah-authorization.rs)
- [ah-platform-sdk.rs](https://github.com/atto-holdings/ah-platform-sdk.rs)

Organization policy: [.github](https://github.com/atto-holdings/.github). Architecture: [atto-holdings-docs](https://github.com/atto-holdings/atto-holdings-docs). These links describe intended boundaries, not necessarily existing Cargo dependencies.

## Engineering and verification

Rust 2024; no Python source, scripts or tooling. For initialized Cargo projects: `cargo fmt --all -- --check`, `cargo clippy --all-targets --all-features -- -D warnings`, `cargo test --all-targets --all-features`. Add boundary, invariant, failure and cross-repository contract tests.

## Current implementation (December 3, 2026)

Simulation-only route availability model; authentication and request validation remain separate gates. The Rust 2024 crate, committed lockfile and local CI are on `main` via [PR #1](https://github.com/atto-holdings/ah-bank-api.rs/pull/1). The exact PR head passed the tracked Python-artifact check, Rust formatting, Clippy and locked debug/release tests before merge. This is an initial simulation-only primitive; it does not implement the entire mission or prove production readiness.

## Readiness

Development only. Use synthetic data and simulated funds; no production, custody, licensing or regulated-service claims until independently approved.

## Ownership and integration boundaries

Exposes Bank orchestration using contracts, identity and authorization; SDK and web consume the API. Does not access storage or bypass domain validation.

## Implementation baseline and next milestones

Design target: simulated HTTP interface only.

Define versioned mock endpoints, authentication boundaries, request IDs, typed failures and contract tests.

Keep the status and links current when a contract or milestone changes. All examples and tests must use synthetic data; no live financial operations.
