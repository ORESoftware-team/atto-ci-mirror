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

## Current implementation (December 3, 2026)

The default branch has a repository mission and architectural scope. The root `Cargo.toml` and standard `.github/workflows/ci.yml` were not found on `main` during the coverage audit. The capabilities above are planned, not verified working features. Next milestone: initialize the Rust 2024 crate, add domain-specific tests and wire verified CI.

## Readiness

Development only. Use synthetic data and simulated funds; no production, custody, licensing or regulated-service claims until independently approved.

## Ownership and integration boundaries

Uses `ah-platform-sdk.rs` for API access and `ah-platform-sandbox.rs` for local exercises; `ah-authorization.rs` defines permissions. The CLI must not write directly to ledger storage.

## Implementation baseline and next milestones

Initial goal: a Rust CLI for local development and audited operator workflows.

Add environment selection, read-only commands, synthetic transfer demonstrations and negative permission tests; exclude production override commands.

Keep the status and links current when a contract or milestone changes. All examples and tests must use synthetic data; no live financial operations.
