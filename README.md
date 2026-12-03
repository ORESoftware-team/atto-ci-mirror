# ah-financial.rs

Atto Financial product orchestration for Atto Holdings.

## Mission and scope

Coordinate lending and financing workflows while retaining distinct credit and accounting boundaries. These are target capabilities, not a claim of current implementation.

## Repository relationships

- [ah-lending.rs](https://github.com/atto-holdings/ah-lending.rs)
- [ah-underwriting.rs](https://github.com/atto-holdings/ah-underwriting.rs)
- [ah-credit-risk.rs](https://github.com/atto-holdings/ah-credit-risk.rs)
- [ah-ledger.rs](https://github.com/atto-holdings/ah-ledger.rs)

Organization policy: [.github](https://github.com/atto-holdings/.github). Architecture: [atto-holdings-docs](https://github.com/atto-holdings/atto-holdings-docs). These links describe intended boundaries, not necessarily existing Cargo dependencies.

## Engineering and verification

Rust 2024; no Python source, scripts or tooling. For initialized Cargo projects: `cargo fmt --all -- --check`, `cargo clippy --all-targets --all-features -- -D warnings`, `cargo test --all-targets --all-features`. Add boundary, invariant, failure and cross-repository contract tests.

## Current implementation (December 3, 2026)

Simulation-only financing capability gate, denying live origination and equity reservation. The Rust 2024 crate, committed lockfile and local CI are on `main` via [PR #1](https://github.com/atto-holdings/ah-financial.rs/pull/1). The exact PR head passed the tracked Python-artifact check, Rust formatting, Clippy and locked debug/release tests before merge. This is an initial simulation-only primitive; it does not implement the entire mission or prove production readiness.

## Readiness

Development only. Use synthetic data and simulated funds; no production, custody, licensing or regulated-service claims until independently approved.

## Ownership and integration boundaries

Orchestrates business and startup financing; lending owns loan rules, underwriting and credit risk own assessments, equity and cap-table own commitment tracking, ledger owns accounting, private credit models separate funding.

## Implementation baseline and next milestones

Product target: USD 20,000–50,000 loans and at most 1% aggregate equity participation; no actual loan offers.

Build a synthetic application-to-repayment workflow, explicit approvals and atomic affiliate equity reservations; keep debt-only option.

Keep the status and links current when a contract or milestone changes. All examples and tests must use synthetic data; no live financial operations.

## Engineering context and integration contract

**Layer:** Business financing product. Lending and underwriting own rules; cap table and equity enforce reservations; Atto origination and servicing own lifecycle.

### Representative scenario

A synthetic $35k application requests 50 bps equity while an affiliate holds 60 bps: reject the commitment.

### Next acceptance gate

Integrate debt-only workflow, atomic equity reservation and explicit human approval.

### Contribution and evidence

Keep the existing current-status section accurate. Review the [engineering charter](https://github.com/atto-holdings/.github/blob/main/AGENTS.md), [group architecture](https://github.com/atto-holdings/atto-holdings-docs) and [production gates](https://github.com/atto-holdings/ah-holdings/blob/main/PRODUCTION-GATES.md). This scenario is a target, not an assertion that it executes today. Changes must preserve privacy, explicit authorization and synthetic-only operation. No Python.

## Cross-organization finance collaboration

- **Design peer:** [atto-xo-docs](https://github.com/atto-xo/atto-xo-docs). Compare separation of financial decisions, evidence, customer authorization and research.
- **Local integration:** Use the related repositories and ownership boundaries above as planned contracts, not as proof of existing imports.
- **[Questor Ledger](https://github.com/questor-ledger):** candidate for a design comparison; inventory and interfaces remain unverified.
- **Evidence:** Exchange reviewed synthetic fixtures and versioned contracts only, with source revisions, negative cases and executed results. Do not exchange customer records, secrets, licensed feeds or balance access. Collaboration is proposed, not implemented or production-qualified.
