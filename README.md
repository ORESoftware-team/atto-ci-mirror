# ah-investments.rs

Investment instruments and lifecycle for Atto Holdings.

## Mission and scope

Model orders, holdings and instrument lifecycle with explicit execution and valuation boundaries. These are target capabilities, not a claim of current implementation.

## Repository relationships

- [ah-assets.rs](https://github.com/atto-holdings/ah-assets.rs)
- [ah-portfolio.rs](https://github.com/atto-holdings/ah-portfolio.rs)
- [ah-wealth.rs](https://github.com/atto-holdings/ah-wealth.rs)
- [ah-private-credit.rs](https://github.com/atto-holdings/ah-private-credit.rs)

Organization policy: [.github](https://github.com/atto-holdings/.github). Architecture: [atto-holdings-docs](https://github.com/atto-holdings/atto-holdings-docs). These links describe intended boundaries, not necessarily existing Cargo dependencies.

## Engineering and verification

Rust 2024; no Python source, scripts or tooling. For initialized Cargo projects: `cargo fmt --all -- --check`, `cargo clippy --all-targets --all-features -- -D warnings`, `cargo test --all-targets --all-features`. Add boundary, invariant, failure and cross-repository contract tests.

## Readiness

Development only. Use synthetic data and simulated funds; no production, custody, licensing or regulated-service claims until independently approved.
