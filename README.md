# ah-compliance.rs

Compliance workflow and evidence interfaces for Atto Holdings.

## Mission and scope

Track rule versions, review decisions and evidence; do not claim regulatory approval or automated legal compliance. These are target capabilities, not a claim of current implementation.

## Repository relationships

- [ah-audit.rs](https://github.com/atto-holdings/ah-audit.rs)
- [ah-privacy.rs](https://github.com/atto-holdings/ah-privacy.rs)
- [ah-underwriting.rs](https://github.com/atto-holdings/ah-underwriting.rs)
- [ah-fraud-detection.rs](https://github.com/atto-holdings/ah-fraud-detection.rs)

Organization policy: [.github](https://github.com/atto-holdings/.github). Architecture: [atto-holdings-docs](https://github.com/atto-holdings/atto-holdings-docs). These links describe intended boundaries, not necessarily existing Cargo dependencies.

## Engineering and verification

Rust 2024; no Python source, scripts or tooling. For initialized Cargo projects: `cargo fmt --all -- --check`, `cargo clippy --all-targets --all-features -- -D warnings`, `cargo test --all-targets --all-features`. Add boundary, invariant, failure and cross-repository contract tests.

## Current implementation (December 3, 2026)

Evidence review status predicate; reviewed evidence is not legal or regulatory approval. The Rust 2024 crate, committed lockfile and local CI are on `main` via [PR #1](https://github.com/atto-holdings/ah-compliance.rs/pull/1). The exact PR head passed the tracked Python-artifact check, Rust formatting, Clippy and locked debug/release tests before merge. This is an initial simulation-only primitive; it does not implement the entire mission or prove production readiness.

## Readiness

Development only. Use synthetic data and simulated funds; no production, custody, licensing or regulated-service claims until independently approved.

## Ownership and integration boundaries

Owns jurisdiction-specific capability and control policy; identity supplies verification evidence, fraud detection supplies signals, privacy handles minimization, product services consult policy before regulated actions.

## Implementation baseline and next milestones

Design target: simulated policy evaluation, not a claim of regulatory compliance or authorization.

Define default-disabled country/product matrix, version rules, record reasoned decisions and test unknown jurisdictions; obtain qualified legal review before live use.

Keep the status and links current when a contract or milestone changes. All examples and tests must use synthetic data; no live financial operations.

## Engineering context and integration contract

**Layer:** Jurisdiction policy. Identity and fraud detection supply evidence; products consult capability decisions; Atto compliance coordinates cases.

### Representative scenario

An unsupported jurisdiction fails closed instead of inheriting another jurisdiction's permissions.

### Next acceptance gate

Build versioned capability matrix and audit decision reasons; legal review remains mandatory.

### Contribution and evidence

Keep the existing current-status section accurate. Review the [engineering charter](https://github.com/atto-holdings/.github/blob/main/AGENTS.md), [group architecture](https://github.com/atto-holdings/atto-holdings-docs) and [production gates](https://github.com/atto-holdings/ah-holdings/blob/main/PRODUCTION-GATES.md). This scenario is a target, not an assertion that it executes today. Changes must preserve privacy, explicit authorization and synthetic-only operation. No Python.
