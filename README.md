# ah-privacy.rs

Privacy and sensitive-data handling controls for Atto Holdings.

## Mission and scope

Define minimization, retention, redaction and data-access boundaries; use synthetic data for tests. These are target capabilities, not a claim of current implementation.

## Repository relationships

- [ah-identity.rs](https://github.com/atto-holdings/ah-identity.rs)
- [ah-audit.rs](https://github.com/atto-holdings/ah-audit.rs)
- [ah-security.rs](https://github.com/atto-holdings/ah-security.rs)
- [ah-compliance.rs](https://github.com/atto-holdings/ah-compliance.rs)

Organization policy: [.github](https://github.com/atto-holdings/.github). Architecture: [atto-holdings-docs](https://github.com/atto-holdings/atto-holdings-docs). These links describe intended boundaries, not necessarily existing Cargo dependencies.

## Engineering and verification

Rust 2024; no Python source, scripts or tooling. For initialized Cargo projects: `cargo fmt --all -- --check`, `cargo clippy --all-targets --all-features -- -D warnings`, `cargo test --all-targets --all-features`. Add boundary, invariant, failure and cross-repository contract tests.

## Current implementation (December 3, 2026)

The default branch has a repository mission and architectural scope. The root `Cargo.toml` and standard `.github/workflows/ci.yml` were not found on `main` during the coverage audit. The capabilities above are planned, not verified working features. Next milestone: initialize the Rust 2024 crate, add domain-specific tests and wire verified CI.

## Readiness

Development only. Use synthetic data and simulated funds; no production, custody, licensing or regulated-service claims until independently approved.

## Ownership and integration boundaries

Owns data minimization, retention and disclosure policy; identity limits collection, compliance supplies legal requirements, audit records authorized disclosures, infrastructure applies access controls.

## Implementation baseline and next milestones

Design target: privacy controls and due process, not immunity from lawful orders.

Map synthetic data classes and retention rules, implement deletion/redaction contracts and test unauthorized disclosure; document lawful request review.

Keep the status and links current when a contract or milestone changes. All examples and tests must use synthetic data; no live financial operations.
