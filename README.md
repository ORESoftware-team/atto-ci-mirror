# ah-fraud-detection.rs

Fraud signal and review workflows for Atto Holdings.

## Mission and scope

Model deterministic signals, thresholds and review routing with explainability and false-positive testing. These are target capabilities, not a claim of current implementation.

## Repository relationships

- [ah-pay.rs](https://github.com/atto-holdings/ah-pay.rs)
- [ah-cards.rs](https://github.com/atto-holdings/ah-cards.rs)
- [ah-identity.rs](https://github.com/atto-holdings/ah-identity.rs)
- [ah-compliance.rs](https://github.com/atto-holdings/ah-compliance.rs)

Organization policy: [.github](https://github.com/atto-holdings/.github). Architecture: [atto-holdings-docs](https://github.com/atto-holdings/atto-holdings-docs). These links describe intended boundaries, not necessarily existing Cargo dependencies.

## Engineering and verification

Rust 2024; no Python source, scripts or tooling. For initialized Cargo projects: `cargo fmt --all -- --check`, `cargo clippy --all-targets --all-features -- -D warnings`, `cargo test --all-targets --all-features`. Add boundary, invariant, failure and cross-repository contract tests.

## Current implementation (December 3, 2026)

Deterministic synthetic signal routing to human review, including missing data and threshold boundaries. The Rust 2024 crate, committed lockfile and local CI are on `main` via [PR #1](https://github.com/atto-holdings/ah-fraud-detection.rs/pull/1). The exact PR head passed the tracked Python-artifact check, Rust formatting, Clippy and locked debug/release tests before merge. This is an initial simulation-only primitive; it does not implement the entire mission or prove production readiness.

## Readiness

Development only. Use synthetic data and simulated funds; no production, custody, licensing or regulated-service claims until independently approved.

## Ownership and integration boundaries

Owns fraud signals and risk review, separate from credit underwriting; Pay, Bank and identity provide events, compliance and authorization enforce approved decisions, audit preserves evidence.

## Implementation baseline and next milestones

Design target: simulated risk signals and controlled review, not production surveillance.

Build synthetic event rules, explainable alerts, false-positive review and replay tests; no opaque automated account restrictions without approved policy.

Keep the status and links current when a contract or milestone changes. All examples and tests must use synthetic data; no live financial operations.

## Engineering context and integration contract

**Layer:** Risk signals. Payment and identity events feed deterministic rules; Atto fraud actors correlate over time; compliance reviews actions.

### Representative scenario

A duplicated event cannot inflate a risk score twice or trigger an unreviewed restriction.

### Next acceptance gate

Test window boundaries, false positives, ordering and explicit review outcomes.

### Contribution and evidence

Keep the existing current-status section accurate. Review the [engineering charter](https://github.com/atto-holdings/.github/blob/main/AGENTS.md), [group architecture](https://github.com/atto-holdings/atto-holdings-docs) and [production gates](https://github.com/atto-holdings/ah-holdings/blob/main/PRODUCTION-GATES.md). This scenario is a target, not an assertion that it executes today. Changes must preserve privacy, explicit authorization and synthetic-only operation. No Python.

## Cross-organization finance collaboration

- **Design peer:** [atto-xo-model-evals.rs](https://github.com/atto-xo/atto-xo-model-evals.rs). Compare calibration, false-positive evaluation, versioned model lineage and independent review.
- **Local integration:** Use the related repositories and ownership boundaries above as planned contracts, not as proof of existing imports.
- **[Questor Ledger](https://github.com/questor-ledger):** candidate for a design comparison; inventory and interfaces remain unverified.
- **Evidence:** Exchange reviewed synthetic fixtures and versioned contracts only, with source revisions, negative cases and executed results. Do not exchange customer records, secrets, licensed feeds or balance access. Collaboration is proposed, not implemented or production-qualified.
