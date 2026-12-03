# ah-underwriting.rs

Underwriting decision workflow for Atto Holdings.

## Mission and scope

Validate evidence and version decision rules; retain explanations and route exceptions for review. These are target capabilities, not a claim of current implementation.

## Repository relationships

- [ah-lending.rs](https://github.com/atto-holdings/ah-lending.rs)
- [ah-credit-risk.rs](https://github.com/atto-holdings/ah-credit-risk.rs)
- [ah-compliance.rs](https://github.com/atto-holdings/ah-compliance.rs)
- [ah-audit.rs](https://github.com/atto-holdings/ah-audit.rs)

Organization policy: [.github](https://github.com/atto-holdings/.github). Architecture: [atto-holdings-docs](https://github.com/atto-holdings/atto-holdings-docs). These links describe intended boundaries, not necessarily existing Cargo dependencies.

## Engineering and verification

Rust 2024; no Python source, scripts or tooling. For initialized Cargo projects: `cargo fmt --all -- --check`, `cargo clippy --all-targets --all-features -- -D warnings`, `cargo test --all-targets --all-features`. Add boundary, invariant, failure and cross-repository contract tests.

## Current implementation (December 3, 2026)

Evidence and review lifecycle, with recommendation distinct from origination. The Rust 2024 crate, committed lockfile and local CI are on `main` via [PR #1](https://github.com/atto-holdings/ah-underwriting.rs/pull/1). The exact PR head passed the tracked Python-artifact check, Rust formatting, Clippy and locked debug/release tests before merge. This is an initial simulation-only primitive; it does not implement the entire mission or prove production readiness.

## Readiness

Development only. Use synthetic data and simulated funds; no production, custody, licensing or regulated-service claims until independently approved.

## Ownership and integration boundaries

Owns evidence-based borrower assessment and explainable eligibility recommendations; lending applies product limits, credit risk assesses portfolio exposure, identity supplies verified applicant context, Financial owns orchestration.

## Implementation baseline and next milestones

Design target: explainable simulated assessments, not binding credit decisions.

Define synthetic borrower facts, transparent decision reasons, missing-data handling, policy versions and fairness review; test rejection and boundary cases.

Keep the status and links current when a contract or milestone changes. All examples and tests must use synthetic data; no live financial operations.
