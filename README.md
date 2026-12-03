# ah-platform-cli.rs

Rust CLI for operators and developers for Atto Holdings.

## Mission and scope

Provide auditable least-privilege commands and explicit environment selection. These are target capabilities, not a claim of current implementation.

## Repository relationships

- [ah-platform-sdk.rs](https://github.com/atto-holdings/ah-platform-sdk.rs)
- [ah-platform-sandbox.rs](https://github.com/atto-holdings/ah-platform-sandbox.rs)
- [ah-authorization.rs](https://github.com/atto-holdings/ah-authorization.rs)

Organization policy: [.github](https://github.com/atto-holdings/.github). Architecture: [atto-holdings-docs](https://github.com/atto-holdings/atto-holdings-docs). These links describe intended boundaries, not necessarily existing Cargo dependencies.

## Engineering and verification

Rust 2024 for Rust code; no Python source, scripts or tooling. For initialized Cargo projects: `cargo fmt --all -- --check`, `cargo clippy --all-targets --all-features -- -D warnings`, `cargo test --all-targets --all-features`. Add repository-specific invariant and integration tests; apply organization checks to non-Cargo repositories.

## Current implementation (December 3, 2026)

Command parsing primitive requiring explicit sandbox flag for simulation; no executable CLI yet. The Rust 2024 crate, committed lockfile and local CI are on `main` via [PR #1](https://github.com/atto-holdings/ah-platform-cli.rs/pull/1). The exact PR head passed the tracked Python-artifact check, Rust formatting, Clippy and locked debug/release tests before merge. This is an initial simulation-only primitive; it does not implement the entire mission or prove production readiness.

## Readiness

Development only. Use synthetic data and simulated funds; no production, custody, licensing or regulated-service claims until independently approved.

## Ownership and integration boundaries

Uses `ah-platform-sdk.rs` for API access and `ah-platform-sandbox.rs` for local exercises; `ah-authorization.rs` defines permissions. The CLI must not write directly to ledger storage.

## Implementation baseline and next milestones

Initial goal: a Rust CLI for local development and audited operator workflows.

Add environment selection, read-only commands, synthetic transfer demonstrations and negative permission tests; exclude production override commands.

Keep the status and links current when a contract or milestone changes. All examples and tests must use synthetic data; no live financial operations.

## Engineering context and integration contract

**Layer:** Operator/developer interface. SDK handles requests; sandbox provides local synthetic operations; authorization gates commands; never directly edit ledger state.

### Representative scenario

An operator inspects a pending transaction and requests reconciliation rather than force-settling it.

### Next acceptance gate

Implement explicit environment selection, safe defaults and test denial of unauthorized actions.

### Contribution and evidence

Keep the existing current-status section accurate. Review the [engineering charter](https://github.com/atto-holdings/.github/blob/main/AGENTS.md), [group architecture](https://github.com/atto-holdings/atto-holdings-docs) and [production gates](https://github.com/atto-holdings/ah-holdings/blob/main/PRODUCTION-GATES.md). This scenario is a target, not an assertion that it executes today. Changes must preserve privacy, explicit authorization and synthetic-only operation. No Python.

## Cross-organization finance collaboration

- **Design peer:** [atto-xo-cli.rs](https://github.com/atto-xo/atto-xo-cli.rs). Compare typed command validation, dry-run mode and stable exit statuses.
- **Local integration:** Use the related repositories and ownership boundaries above as planned contracts, not as proof of existing imports.
- **[Questor Ledger](https://github.com/questor-ledger):** candidate for a design comparison; inventory and interfaces remain unverified.
- **Evidence:** Exchange reviewed synthetic fixtures and versioned contracts only, with source revisions, negative cases and executed results. Do not exchange customer records, secrets, licensed feeds or balance access. Collaboration is proposed, not implemented or production-qualified.
