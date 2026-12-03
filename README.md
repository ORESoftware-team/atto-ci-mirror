# ah-wealth.rs

Atto Wealth product orchestration for Atto Holdings.

## Mission and scope

Coordinate portfolio and investment workflows with risk and suitability boundaries; no investment-service claims. These are target capabilities, not a claim of current implementation.

## Repository relationships

- [ah-portfolio.rs](https://github.com/atto-holdings/ah-portfolio.rs)
- [ah-investments.rs](https://github.com/atto-holdings/ah-investments.rs)
- [ah-wealth-risk.rs](https://github.com/atto-holdings/ah-wealth-risk.rs)
- [ah-assets.rs](https://github.com/atto-holdings/ah-assets.rs)

Organization policy: [.github](https://github.com/atto-holdings/.github). Architecture: [atto-holdings-docs](https://github.com/atto-holdings/atto-holdings-docs). These links describe intended boundaries, not necessarily existing Cargo dependencies.

## Engineering and verification

Rust 2024; no Python source, scripts or tooling. For initialized Cargo projects: `cargo fmt --all -- --check`, `cargo clippy --all-targets --all-features -- -D warnings`, `cargo test --all-targets --all-features`. Add boundary, invariant, failure and cross-repository contract tests.

## Readiness

Development only. Use synthetic data and simulated funds; no production, custody, licensing or regulated-service claims until independently approved.
