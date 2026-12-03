# ah-fx.rs

Foreign exchange quotation and conversion for Atto Holdings.

## Mission and scope

Represent rates, explicit rounding, quote expiry and conversion outcomes without floating-point money. These are target capabilities, not a claim of current implementation.

## Repository relationships

- [ah-currencies.rs](https://github.com/atto-holdings/ah-currencies.rs)
- [ah-financial-core.rs](https://github.com/atto-holdings/ah-financial-core.rs)
- [ah-settlement.rs](https://github.com/atto-holdings/ah-settlement.rs)
- [ah-pay.rs](https://github.com/atto-holdings/ah-pay.rs)

Organization policy: [.github](https://github.com/atto-holdings/.github). Architecture: [atto-holdings-docs](https://github.com/atto-holdings/atto-holdings-docs). These links describe intended boundaries, not necessarily existing Cargo dependencies.

## Engineering and verification

Rust 2024; no Python source, scripts or tooling. For initialized Cargo projects: `cargo fmt --all -- --check`, `cargo clippy --all-targets --all-features -- -D warnings`, `cargo test --all-targets --all-features`. Add boundary, invariant, failure and cross-repository contract tests.

## Current implementation (December 3, 2026)

Exact rational minor-unit conversion; zero rates, overflow and inexact results rejected. The Rust 2024 crate, committed lockfile and local CI are on `main` via [PR #1](https://github.com/atto-holdings/ah-fx.rs/pull/1). The exact PR head passed the tracked Python-artifact check, Rust formatting, Clippy and locked debug/release tests before merge. This is an initial simulation-only primitive; it does not implement the entire mission or prove production readiness.

## Readiness

Development only. Use synthetic data and simulated funds; no production, custody, licensing or regulated-service claims until independently approved.

## Ownership and integration boundaries

Owns conversion quotes and exact conversion rules; currencies and financial core supply scales and arithmetic; Pay, Bank and Wealth consume quotes; ledger records each asset leg separately.

## Implementation baseline and next milestones

Design target: simulated FX, no market feeds, execution or dealing.

Model rational rates, quote expiry, explicit rounding and fee attribution; test overflow, stale rates and conservation per asset.

Keep the status and links current when a contract or milestone changes. All examples and tests must use synthetic data; no live financial operations.

## Engineering context and integration contract

**Layer:** Currency conversion. Currencies and assets define identity and scale; core supplies checked arithmetic; Pay and Wealth consume quoted conversions.

### Representative scenario

A quote expires before execution: reject it rather than silently choosing a new rate.

### Next acceptance gate

Define rate provenance, validity, fee accounting and explicit rounding; test overflow and cross-currency conservation.

### Contribution and evidence

Keep the existing current-status section accurate. Review the [engineering charter](https://github.com/atto-holdings/.github/blob/main/AGENTS.md), [group architecture](https://github.com/atto-holdings/atto-holdings-docs) and [production gates](https://github.com/atto-holdings/ah-holdings/blob/main/PRODUCTION-GATES.md). This scenario is a target, not an assertion that it executes today. Changes must preserve privacy, explicit authorization and synthetic-only operation. No Python.

## Cross-organization finance collaboration

- **Design peer:** [atto-xo-market-data.rs](https://github.com/atto-xo/atto-xo-market-data.rs). Compare source timestamps, stale quote rejection, currency precision and explicit rounding.
- **Local integration:** Use the related repositories and ownership boundaries above as planned contracts, not as proof of existing imports.
- **[Questor Ledger](https://github.com/questor-ledger):** candidate for a design comparison; inventory and interfaces remain unverified.
- **Evidence:** Exchange reviewed synthetic fixtures and versioned contracts only, with source revisions, negative cases and executed results. Do not exchange customer records, secrets, licensed feeds or balance access. Collaboration is proposed, not implemented or production-qualified.
