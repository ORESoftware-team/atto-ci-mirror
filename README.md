# ah-platform-sdk.rs

Typed platform client SDK for Atto Holdings.

## Mission and scope

Version clients and errors; make request identity and retries explicit. These are target capabilities, not a claim of current implementation.

## Repository relationships

- [ah-contracts.rs](https://github.com/atto-holdings/ah-contracts.rs)
- [ah-bank-api.rs](https://github.com/atto-holdings/ah-bank-api.rs)
- [ah-identity.rs](https://github.com/atto-holdings/ah-identity.rs)

Organization policy: [.github](https://github.com/atto-holdings/.github). Architecture: [atto-holdings-docs](https://github.com/atto-holdings/atto-holdings-docs). These links describe intended boundaries, not necessarily existing Cargo dependencies.

## Engineering and verification

Rust 2024 for Rust code; no Python source, scripts or tooling. For initialized Cargo projects: `cargo fmt --all -- --check`, `cargo clippy --all-targets --all-features -- -D warnings`, `cargo test --all-targets --all-features`. Add repository-specific invariant and integration tests; apply organization checks to non-Cargo repositories.

## Current implementation (December 3, 2026)

Request retry classification; uncertain mutations are not automatically replayed. The Rust 2024 crate, committed lockfile and local CI are on `main` via [PR #1](https://github.com/atto-holdings/ah-platform-sdk.rs/pull/1). The exact PR head passed the tracked Python-artifact check, Rust formatting, Clippy and locked debug/release tests before merge. This is an initial simulation-only primitive; it does not implement the entire mission or prove production readiness.

## Readiness

Development only. Use synthetic data and simulated funds; no production, custody, licensing or regulated-service claims until independently approved.

## Ownership and integration boundaries

Consumes wire contracts from `ah-contracts.rs` and documented APIs from `ah-bank-api.rs`; identity supplies authenticated sessions. `ah-platform-cli.rs` and product UIs consume the SDK.

## Implementation baseline and next milestones

Initial goal: SDK for simulated services; no assumption of an available live API.

Implement typed requests and responses, explicit errors, idempotency keys, deadlines and mock transport tests; never retry ambiguous writes without a stable key.

Keep the status and links current when a contract or milestone changes. All examples and tests must use synthetic data; no live financial operations.

## Engineering context and integration contract

**Layer:** Typed client boundary. Bank API and contracts provide protocol schemas; CLI and web consume typed clients; authorization remains server-side.

### Representative scenario

A timeout occurs after a write: retry using the same operation identity rather than generating a new transfer.

### Next acceptance gate

Test transport failure, schema incompatibility, deadlines and error mapping with a mock server.

### Contribution and evidence

Keep the existing current-status section accurate. Review the [engineering charter](https://github.com/atto-holdings/.github/blob/main/AGENTS.md), [group architecture](https://github.com/atto-holdings/atto-holdings-docs) and [production gates](https://github.com/atto-holdings/ah-holdings/blob/main/PRODUCTION-GATES.md). This scenario is a target, not an assertion that it executes today. Changes must preserve privacy, explicit authorization and synthetic-only operation. No Python.

## Cross-organization finance collaboration

- **Design peer:** [atto-xo-clients](https://github.com/atto-xo/atto-xo-clients). Compare versioned clients, explicit simulation flags, typed errors and permission boundaries.
- **Local integration:** Use the related repositories and ownership boundaries above as planned contracts, not as proof of existing imports.
- **[Questor Ledger](https://github.com/questor-ledger):** candidate for a design comparison; inventory and interfaces remain unverified.
- **Evidence:** Exchange reviewed synthetic fixtures and versioned contracts only, with source revisions, negative cases and executed results. Do not exchange customer records, secrets, licensed feeds or balance access. Collaboration is proposed, not implemented or production-qualified.
