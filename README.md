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

## Current implementation (December 3, 2026)

Technical release evidence completeness gate; no production certification. The Rust 2024 crate, committed lockfile and local CI are on `main` via [PR #1](https://github.com/atto-holdings/ah-security.rs/pull/1). The exact PR head passed the tracked Python-artifact check, Rust formatting, Clippy and locked debug/release tests before merge. This is an initial simulation-only primitive; it does not implement the entire mission or prove production readiness.

## Readiness

Development only. Use synthetic data and simulated funds; no production, custody, licensing or regulated-service claims until independently approved.

## Ownership and integration boundaries

Owns shared security architecture and operational controls; identity, crypto, authorization, privacy and fraud detection implement distinct controls; infrastructure applies them and verification tests critical invariants.

## Implementation baseline and next milestones

Design target: security orchestration and shared controls, not a claim of audited or backdoor-free software.

Create threat models, security control inventory, secure configuration checks, incident and recovery exercises; require independent reviews for sensitive releases.

Keep the status and links current when a contract or milestone changes. All examples and tests must use synthetic data; no live financial operations.
