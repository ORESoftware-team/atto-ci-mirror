# ah-platform-cli.rs

Rust CLI for operators and developers for Atto Holdings.

## Mission and scope

Provide auditable least-privilege commands and explicit environment selection. These are target capabilities, not a claim of current implementation.

## Repository relationships

- [ah-platform-sdk.rs](https://github.com/atto-holdings/ah-platform-sdk.rs)
- [ah-platform-sandbox.rs](https://github.com/atto-holdings/ah-platform-sandbox.rs)
- [ah-authorization.rs](https://github.com/atto-holdings/ah-authorization.rs)

Organization policy: [.github](https://github.com/atto-holdings/.github). Architecture: [atto-holdings-docs](https://github.com/atto-holdings/atto-holdings-docs). These links describe intended boundaries, not necessarily existing Cargo dependencies.

## Engineering and verification

Rust 2024 for Rust code; no Python source, scripts or tooling. For initialized Cargo projects: `cargo fmt --all -- --check`, `cargo clippy --all-targets --all-features -- -D warnings`, `cargo test --all-targets --all-features`. Add repository-specific invariant and integration tests; apply organization checks to non-Cargo repositories.

## Readiness

Development only. Use synthetic data and simulated funds; no production, custody, licensing or regulated-service claims until independently approved.
