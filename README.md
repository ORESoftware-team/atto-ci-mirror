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

## Engineering context and integration contract

**Layer:** Borrower assessment. Identity supplies applicant facts; lending owns product rules; credit risk consumes assessments; Atto underwriting coordinates reviews.

### Representative scenario

A missing financial statement produces an incomplete-evidence decision rather than a fabricated score.

### Next acceptance gate

Implement versioned reason codes, deterministic evidence tests and explicit reviewer decisions.

### Contribution and evidence

Keep the existing current-status section accurate. Review the [engineering charter](https://github.com/atto-holdings/.github/blob/main/AGENTS.md), [group architecture](https://github.com/atto-holdings/atto-holdings-docs) and [production gates](https://github.com/atto-holdings/ah-holdings/blob/main/PRODUCTION-GATES.md). This scenario is a target, not an assertion that it executes today. Changes must preserve privacy, explicit authorization and synthetic-only operation. No Python.

## Cross-organization finance collaboration

- **Design peer:** [atto-xo-model-evals.rs](https://github.com/atto-xo/atto-xo-model-evals.rs). Compare versioned evaluation, independent review and negative cases; credit decisions need separate validation.
- **Local integration:** Use the related repositories and ownership boundaries above as planned contracts, not as proof of existing imports.
- **[Questor Ledger](https://github.com/questor-ledger):** candidate for a design comparison; inventory and interfaces remain unverified.
- **Evidence:** Exchange reviewed synthetic fixtures and versioned contracts only, with source revisions, negative cases and executed results. Do not exchange customer records, secrets, licensed feeds or balance access. Collaboration is proposed, not implemented or production-qualified.
