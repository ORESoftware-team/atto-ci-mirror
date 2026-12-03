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

## Engineering context and integration contract

**Layer:** Security architecture. Identity, authorization, crypto and privacy implement controls; infrastructure applies configuration; audit preserves evidence.

### Representative scenario

A service requests a capability it does not possess: deny and record a redacted reason.

### Next acceptance gate

Maintain threat models, isolation tests, incident exercises and independently reviewed control evidence.

### Contribution and evidence

Keep the existing current-status section accurate. Review the [engineering charter](https://github.com/atto-holdings/.github/blob/main/AGENTS.md), [group architecture](https://github.com/atto-holdings/atto-holdings-docs) and [production gates](https://github.com/atto-holdings/ah-holdings/blob/main/PRODUCTION-GATES.md). This scenario is a target, not an assertion that it executes today. Changes must preserve privacy, explicit authorization and synthetic-only operation. No Python.

## Cross-organization finance collaboration

- **Design peer:** [atto-xo-security-tests](https://github.com/atto-xo/atto-xo-security-tests). Compare defensive authorization and isolation requirements and synthetic negative tests.
- **Local integration:** Use the related repositories and ownership boundaries above as planned contracts, not as proof of existing imports.
- **[Questor Ledger](https://github.com/questor-ledger):** candidate for a design comparison; inventory and interfaces remain unverified.
- **Evidence:** Exchange reviewed synthetic fixtures and versioned contracts only, with source revisions, negative cases and executed results. Do not exchange customer records, secrets, licensed feeds or balance access. Collaboration is proposed, not implemented or production-qualified.
