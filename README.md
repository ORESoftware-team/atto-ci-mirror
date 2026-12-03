# ah-security.rs

Shared security engineering and assurance for Atto Holdings.

## Mission and scope

Define threat models, secure defaults, incident handling and dependency/release assurance; avoid custom cryptography. These are target capabilities, not a claim of current implementation.

## Repository relationships

- [ah-identity.rs](https://github.com/atto-holdings/ah-identity.rs)
- [ah-crypto.rs](https://github.com/atto-holdings/ah-crypto.rs)
- [ah-authorization.rs](https://github.com/atto-holdings/ah-authorization.rs)
- [ah-formal-verification.rs](https://github.com/atto-holdings/ah-formal-verification.rs)

Organization policy: [.github](https://github.com/atto-holdings/.github). Architecture: [atto-holdings-docs](https://github.com/atto-holdings/atto-holdings-docs). These links describe intended boundaries, not necessarily existing Cargo dependencies.

## Engineering and verification

Rust 2024; no Python source, scripts or tooling. For initialized Cargo projects: `cargo fmt --all -- --check`, `cargo clippy --all-targets --all-features -- -D warnings`, `cargo test --all-targets --all-features`. Add boundary, invariant, failure and cross-repository contract tests.

## Readiness

Development only. Use synthetic data and simulated funds; no production, custody, licensing or regulated-service claims until independently approved.
