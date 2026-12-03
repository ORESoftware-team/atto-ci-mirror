# ah-bank-web.rs

Banking customer-facing web interface for Atto Holdings.

## Mission and scope

Provide accessible account and transaction experiences backed by authenticated APIs; never bypass domain validation. These are target capabilities, not a claim of current implementation.

## Repository relationships

- [ah-bank-api.rs](https://github.com/atto-holdings/ah-bank-api.rs)
- [ah-identity.rs](https://github.com/atto-holdings/ah-identity.rs)
- [ah-platform-sdk.rs](https://github.com/atto-holdings/ah-platform-sdk.rs)

Organization policy: [.github](https://github.com/atto-holdings/.github). Architecture: [atto-holdings-docs](https://github.com/atto-holdings/atto-holdings-docs). These links describe intended boundaries, not necessarily existing Cargo dependencies.

## Engineering and verification

Rust 2024; no Python source, scripts or tooling. For initialized Cargo projects: `cargo fmt --all -- --check`, `cargo clippy --all-targets --all-features -- -D warnings`, `cargo test --all-targets --all-features`. Add boundary, invariant, failure and cross-repository contract tests.

## Current implementation (December 3, 2026)

Research and synthetic-account UI capability model; no live account opening or transfer. The Rust 2024 crate, committed lockfile and local CI are on `main` via [PR #1](https://github.com/atto-holdings/ah-bank-web.rs/pull/1). The exact PR head passed the tracked Python-artifact check, Rust formatting, Clippy and locked debug/release tests before merge. This is an initial simulation-only primitive; it does not implement the entire mission or prove production readiness.

## Readiness

Development only. Use synthetic data and simulated funds; no production, custody, licensing or regulated-service claims until independently approved.

## Ownership and integration boundaries

Digital account UI consuming `ah-platform-sdk.rs` and `ah-bank-api.rs`; identity manages sessions; authorization remains server-side; `atto-holdings.github.io` is the separate public corporate site.

## Implementation baseline and next milestones

Design target: no live banking frontend or credential collection.

Build accessible Rust/WASM simulation screens for balances and transfers, explicit error states, session expiry and test fixtures.

Keep the status and links current when a contract or milestone changes. All examples and tests must use synthetic data; no live financial operations.

## Engineering context and integration contract

**Layer:** Digital customer interface. Consume the typed SDK and bank API; identity and authorization remain server-side. Corporate website is separate.

### Representative scenario

Render a synthetic account transfer as pending until a confirmed receipt arrives; show expired sessions and errors.

### Next acceptance gate

Accessible Rust/WASM screens, synthetic fixtures and no direct ledger access.

### Contribution and evidence

Keep the existing current-status section accurate. Review the [engineering charter](https://github.com/atto-holdings/.github/blob/main/AGENTS.md), [group architecture](https://github.com/atto-holdings/atto-holdings-docs) and [production gates](https://github.com/atto-holdings/ah-holdings/blob/main/PRODUCTION-GATES.md). This scenario is a target, not an assertion that it executes today. Changes must preserve privacy, explicit authorization and synthetic-only operation. No Python.

## Cross-organization finance collaboration

- **Design peer:** [atto-xo-web-server.rs](https://github.com/atto-xo/atto-xo-web-server.rs). Compare permission-aware financial views, as-of timestamps and simulation labels.
- **Local integration:** Use the related repositories and ownership boundaries above as planned contracts, not as proof of existing imports.
- **[Questor Ledger](https://github.com/questor-ledger):** candidate for a design comparison; inventory and interfaces remain unverified.
- **Evidence:** Exchange reviewed synthetic fixtures and versioned contracts only, with source revisions, negative cases and executed results. Do not exchange customer records, secrets, licensed feeds or balance access. Collaboration is proposed, not implemented or production-qualified.
