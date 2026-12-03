# ah-financial.rs

Atto Financial product orchestration for Atto Holdings.

## Mission and scope

Coordinate lending and financing workflows while retaining distinct credit and accounting boundaries. These are target capabilities, not a claim of current implementation.

## Repository relationships

- [ah-lending.rs](https://github.com/atto-holdings/ah-lending.rs)
- [ah-underwriting.rs](https://github.com/atto-holdings/ah-underwriting.rs)
- [ah-credit-risk.rs](https://github.com/atto-holdings/ah-credit-risk.rs)
- [ah-ledger.rs](https://github.com/atto-holdings/ah-ledger.rs)

Organization policy: [.github](https://github.com/atto-holdings/.github). Architecture: [atto-holdings-docs](https://github.com/atto-holdings/atto-holdings-docs). These links describe intended boundaries, not necessarily existing Cargo dependencies.

## Engineering and verification

Rust 2024; no Python source, scripts or tooling. For initialized Cargo projects: `cargo fmt --all -- --check`, `cargo clippy --all-targets --all-features -- -D warnings`, `cargo test --all-targets --all-features`. Add boundary, invariant, failure and cross-repository contract tests.

## Current implementation (December 3, 2026)

The default branch has a repository mission and architectural scope. The root `Cargo.toml` and standard `.github/workflows/ci.yml` were not found on `main` during the coverage audit. The capabilities above are planned, not verified working features. Next milestone: initialize the Rust 2024 crate, add domain-specific tests and wire verified CI.

## Readiness

Development only. Use synthetic data and simulated funds; no production, custody, licensing or regulated-service claims until independently approved.

## Ownership and integration boundaries

Orchestrates business and startup financing; lending owns loan rules, underwriting and credit risk own assessments, equity and cap-table own commitment tracking, ledger owns accounting, private credit models separate funding.

## Implementation baseline and next milestones

Product target: USD 20,000–50,000 loans and at most 1% aggregate equity participation; no actual loan offers.

Build a synthetic application-to-repayment workflow, explicit approvals and atomic affiliate equity reservations; keep debt-only option.

Keep the status and links current when a contract or milestone changes. All examples and tests must use synthetic data; no live financial operations.
