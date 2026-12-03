# ah-platform-sdk.rs

Typed platform client SDK for Atto Holdings.

## Mission and scope

Version clients and errors; make request identity and retries explicit. These are target capabilities, not a claim of current implementation.

## Repository relationships

- [ah-contracts.rs](https://github.com/atto-holdings/ah-contracts.rs)
- [ah-bank-api.rs](https://github.com/atto-holdings/ah-bank-api.rs)
- [ah-identity.rs](https://github.com/atto-holdings/ah-identity.rs)

Organization policy: [.github](https://github.com/atto-holdings/.github). Architecture: [atto-holdings-docs](https://github.com/atto-holdings/atto-holdings-docs). These links describe intended boundaries, not necessarily existing Cargo dependencies.

## Engineering and verification

Rust 2024 for Rust code; no Python source, scripts or tooling. For initialized Cargo projects: `cargo fmt --all -- --check`, `cargo clippy --all-targets --all-features -- -D warnings`, `cargo test --all-targets --all-features`. Add repository-specific invariant and integration tests; apply organization checks to non-Cargo repositories.

## Current implementation (December 3, 2026)

The default branch has a repository mission and architectural scope. The root `Cargo.toml` and standard `.github/workflows/ci.yml` were not found on `main` during the coverage audit. The capabilities above are planned, not verified working features. Next milestone: initialize the Rust 2024 crate, add domain-specific tests and wire verified CI.

## Readiness

Development only. Use synthetic data and simulated funds; no production, custody, licensing or regulated-service claims until independently approved.

## Ownership and integration boundaries

Consumes wire contracts from `ah-contracts.rs` and documented APIs from `ah-bank-api.rs`; identity supplies authenticated sessions. `ah-platform-cli.rs` and product UIs consume the SDK.

## Implementation baseline and next milestones

Initial goal: SDK for simulated services; no assumption of an available live API.

Implement typed requests and responses, explicit errors, idempotency keys, deadlines and mock transport tests; never retry ambiguous writes without a stable key.

Keep the status and links current when a contract or milestone changes. All examples and tests must use synthetic data; no live financial operations.
