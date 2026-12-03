# ah-merchant.rs

Merchant onboarding and payment account domain for Atto Holdings.

## Mission and scope

Model merchant identity, capabilities and payment lifecycle with compliance boundaries. These are target capabilities, not a claim of current implementation.

## Repository relationships

- [ah-pay.rs](https://github.com/atto-holdings/ah-pay.rs)
- [ah-invoicing.rs](https://github.com/atto-holdings/ah-invoicing.rs)
- [ah-identity.rs](https://github.com/atto-holdings/ah-identity.rs)
- [ah-compliance.rs](https://github.com/atto-holdings/ah-compliance.rs)

Organization policy: [.github](https://github.com/atto-holdings/.github). Architecture: [atto-holdings-docs](https://github.com/atto-holdings/atto-holdings-docs). These links describe intended boundaries, not necessarily existing Cargo dependencies.

## Engineering and verification

Rust 2024; no Python source, scripts or tooling. For initialized Cargo projects: `cargo fmt --all -- --check`, `cargo clippy --all-targets --all-features -- -D warnings`, `cargo test --all-targets --all-features`. Add boundary, invariant, failure and cross-repository contract tests.

## Current implementation (December 3, 2026)

Merchant onboarding review and suspension lifecycle; no live merchant approval. The Rust 2024 crate, committed lockfile and local CI are on `main` via [PR #1](https://github.com/atto-holdings/ah-merchant.rs/pull/1). The exact PR head passed the tracked Python-artifact check, Rust formatting, Clippy and locked debug/release tests before merge. This is an initial simulation-only primitive; it does not implement the entire mission or prove production readiness.

## Readiness

Development only. Use synthetic data and simulated funds; no production, custody, licensing or regulated-service claims until independently approved.

## Ownership and integration boundaries

Owns merchant profiles and payment acceptance workflow; Pay and payment rails handle execution, invoicing supplies amounts due, ledger and reconciliation handle accounting.

## Implementation baseline and next milestones

Design target: merchant software, no live acquiring or onboarding.

Create synthetic merchant onboarding and payment intents, refunds and dispute state machines; test idempotency and authorization.

Keep the status and links current when a contract or milestone changes. All examples and tests must use synthetic data; no live financial operations.

## Engineering context and integration contract

**Layer:** Merchant domain. Pay consumes merchant identities and payment terms; identity and compliance supply review evidence.

### Representative scenario

A merchant becomes suspended while a payment is settling; new intents are denied without erasing existing obligations.

### Next acceptance gate

Define merchant lifecycle, scoped permissions and controlled settlement cases.

### Contribution and evidence

Keep the existing current-status section accurate. Review the [engineering charter](https://github.com/atto-holdings/.github/blob/main/AGENTS.md), [group architecture](https://github.com/atto-holdings/atto-holdings-docs) and [production gates](https://github.com/atto-holdings/ah-holdings/blob/main/PRODUCTION-GATES.md). This scenario is a target, not an assertion that it executes today. Changes must preserve privacy, explicit authorization and synthetic-only operation. No Python.

## Cross-organization finance collaboration

- **Design peer:** [atto-xo-accounting-ledger.rs](https://github.com/atto-xo/atto-xo-accounting-ledger.rs). Compare fees, transaction identities and reconciliation; keep merchant and paper books separate.
- **Local integration:** Use the related repositories and ownership boundaries above as planned contracts, not as proof of existing imports.
- **[Questor Ledger](https://github.com/questor-ledger):** candidate for a design comparison; inventory and interfaces remain unverified.
- **Evidence:** Exchange reviewed synthetic fixtures and versioned contracts only, with source revisions, negative cases and executed results. Do not exchange customer records, secrets, licensed feeds or balance access. Collaboration is proposed, not implemented or production-qualified.
