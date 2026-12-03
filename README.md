# ah-fraud-detection.rs

Fraud signal and review workflows for Atto Holdings.

## Mission and scope

Model deterministic signals, thresholds and review routing with explainability and false-positive testing. These are target capabilities, not a claim of current implementation.

## Repository relationships

- [ah-pay.rs](https://github.com/atto-holdings/ah-pay.rs)
- [ah-cards.rs](https://github.com/atto-holdings/ah-cards.rs)
- [ah-identity.rs](https://github.com/atto-holdings/ah-identity.rs)
- [ah-compliance.rs](https://github.com/atto-holdings/ah-compliance.rs)

Organization policy: [.github](https://github.com/atto-holdings/.github). Architecture: [atto-holdings-docs](https://github.com/atto-holdings/atto-holdings-docs). These links describe intended boundaries, not necessarily existing Cargo dependencies.

## Engineering and verification

Rust 2024; no Python source, scripts or tooling. For initialized Cargo projects: `cargo fmt --all -- --check`, `cargo clippy --all-targets --all-features -- -D warnings`, `cargo test --all-targets --all-features`. Add boundary, invariant, failure and cross-repository contract tests.

## Current implementation (December 3, 2026)

The root `Cargo.toml` and standard `.github/workflows/ci.yml` were not found on `main` during the coverage audit. The capabilities above are planned, not verified working features. Next milestone: initialize the Rust 2024 crate and add domain-specific tests and verified CI.

## Readiness

Development only. Use synthetic data and simulated funds; no production, custody, licensing or regulated-service claims until independently approved.

## Ownership and integration boundaries

Owns fraud signals and risk review, separate from credit underwriting; Pay, Bank and identity provide events, compliance and authorization enforce approved decisions, audit preserves evidence.

## Implementation baseline and next milestones

Design target: simulated risk signals and controlled review, not production surveillance.

Build synthetic event rules, explainable alerts, false-positive review and replay tests; no opaque automated account restrictions without approved policy.

Keep the status and links current when a contract or milestone changes. All examples and tests must use synthetic data; no live financial operations.
