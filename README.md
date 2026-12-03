# ah-credit-risk.rs

Credit-risk assessment and exposure limits for Atto Holdings.

## Mission and scope

Model deterministic exposure and scenario limits; make assumptions explicit and validate against synthetic cases. These are target capabilities, not a claim of current implementation.

## Repository relationships

- [ah-lending.rs](https://github.com/atto-holdings/ah-lending.rs)
- [ah-underwriting.rs](https://github.com/atto-holdings/ah-underwriting.rs)
- [ah-financial-core.rs](https://github.com/atto-holdings/ah-financial-core.rs)
- [ah-private-credit.rs](https://github.com/atto-holdings/ah-private-credit.rs)

Organization policy: [.github](https://github.com/atto-holdings/.github). Architecture: [atto-holdings-docs](https://github.com/atto-holdings/atto-holdings-docs). These links describe intended boundaries, not necessarily existing Cargo dependencies.

## Engineering and verification

Rust 2024; no Python source, scripts or tooling. For initialized Cargo projects: `cargo fmt --all -- --check`, `cargo clippy --all-targets --all-features -- -D warnings`, `cargo test --all-targets --all-features`. Add boundary, invariant, failure and cross-repository contract tests.

## Current implementation (December 3, 2026)

Checked exposure-limit admission; overflows fail closed, not a credit decision. The Rust 2024 crate, committed lockfile and local CI are on `main` via [PR #1](https://github.com/atto-holdings/ah-credit-risk.rs/pull/1). The exact PR head passed the tracked Python-artifact check, Rust formatting, Clippy and locked debug/release tests before merge. This is an initial simulation-only primitive; it does not implement the entire mission or prove production readiness.

## Readiness

Development only. Use synthetic data and simulated funds; no production, custody, licensing or regulated-service claims until independently approved.

## Ownership and integration boundaries

Owns exposure, default and concentration risk models; underwriting supplies applicant assessments, lending supplies terms, private credit supplies portfolio exposure, treasury monitors funding.

## Implementation baseline and next milestones

Design target: portfolio risk simulations, not validated predictive scoring.

Implement deterministic stress scenarios, expected-loss assumptions, concentration limits and sensitivity tests; document model uncertainty.

Keep the status and links current when a contract or milestone changes. All examples and tests must use synthetic data; no live financial operations.

## Engineering context and integration contract

**Layer:** Risk calculations. Underwriting and loan terms feed exposure models; private credit and treasury consume results.

### Representative scenario

Stress a simulated portfolio under rising default and delayed repayments; show assumptions and uncertainty.

### Next acceptance gate

Implement checked loss calculations, concentration scenarios and model validation.

### Contribution and evidence

Keep the existing current-status section accurate. Review the [engineering charter](https://github.com/atto-holdings/.github/blob/main/AGENTS.md), [group architecture](https://github.com/atto-holdings/atto-holdings-docs) and [production gates](https://github.com/atto-holdings/ah-holdings/blob/main/PRODUCTION-GATES.md). This scenario is a target, not an assertion that it executes today. Changes must preserve privacy, explicit authorization and synthetic-only operation. No Python.

## Cross-organization finance collaboration

- **Design peer:** [atto-xo-forecast-calibration.rs](https://github.com/atto-xo/atto-xo-forecast-calibration.rs). Compare uncertainty calibration, tail scenarios and stale input rejection; retain distinct risk domains.
- **Local integration:** Use the related repositories and ownership boundaries above as planned contracts, not as proof of existing imports.
- **[Questor Ledger](https://github.com/questor-ledger):** candidate for a design comparison; inventory and interfaces remain unverified.
- **Evidence:** Exchange reviewed synthetic fixtures and versioned contracts only, with source revisions, negative cases and executed results. Do not exchange customer records, secrets, licensed feeds or balance access. Collaboration is proposed, not implemented or production-qualified.
