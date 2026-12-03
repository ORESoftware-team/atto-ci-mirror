# ah-merchant.rs

Merchant onboarding and payment account domain for Atto Holdings.

## Mission and scope

Model merchant identity, capabilities and payment lifecycle with compliance boundaries. These are target capabilities, not a claim of current implementation.

## Repository relationships

- [ah-pay.rs](https://github.com/atto-holdings/ah-pay.rs)
- [ah-invoicing.rs](https://github.com/atto-holdings/ah-invoicing.rs)
- [ah-identity.rs](https://github.com/atto-holdings/ah-identity.rs)
- [ah-compliance.rs](https://github.com/atto-holdings/ah-compliance.rs)

Organization policy: [.github](https://github.com/atto-holdings/.github). Architecture: [atto-holdings-docs](https://github.com/atto-holdings/atto-holdings-docs). These links describe intended boundaries, not necessarily existing Cargo dependencies.

## Engineering and verification

Rust 2024; no Python source, scripts or tooling. For initialized Cargo projects: `cargo fmt --all -- --check`, `cargo clippy --all-targets --all-features -- -D warnings`, `cargo test --all-targets --all-features`. Add boundary, invariant, failure and cross-repository contract tests.

## Current implementation (December 3, 2026)

The default branch has a repository mission and architectural scope. The root `Cargo.toml` and standard `.github/workflows/ci.yml` were not found on `main` during the coverage audit. The capabilities above are planned, not verified working features. Next milestone: initialize the Rust 2024 crate, add domain-specific tests and wire verified CI.

## Readiness

Development only. Use synthetic data and simulated funds; no production, custody, licensing or regulated-service claims until independently approved.

## Ownership and integration boundaries

Owns merchant profiles and payment acceptance workflow; Pay and payment rails handle execution, invoicing supplies amounts due, ledger and reconciliation handle accounting.

## Implementation baseline and next milestones

Design target: merchant software, no live acquiring or onboarding.

Create synthetic merchant onboarding and payment intents, refunds and dispute state machines; test idempotency and authorization.

Keep the status and links current when a contract or milestone changes. All examples and tests must use synthetic data; no live financial operations.
