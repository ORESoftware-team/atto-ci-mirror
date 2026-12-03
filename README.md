# ah-ledger.rs

Double-entry accounting and journal invariants for Atto Holdings.

## Mission and scope

Require balanced postings per asset, atomic journal entries, immutable history and idempotency. These are target capabilities, not a claim of current implementation.

## Repository relationships

- [ah-financial-core.rs](https://github.com/atto-holdings/ah-financial-core.rs)
- [ah-currencies.rs](https://github.com/atto-holdings/ah-currencies.rs)
- [ah-accounts.rs](https://github.com/atto-holdings/ah-accounts.rs)
- [ah-reconciliation.rs](https://github.com/atto-holdings/ah-reconciliation.rs)

Organization policy: [.github](https://github.com/atto-holdings/.github). Architecture: [atto-holdings-docs](https://github.com/atto-holdings/atto-holdings-docs). These links describe intended boundaries, not necessarily existing Cargo dependencies.

## Engineering and verification

Rust 2024; no Python source, scripts or tooling. For initialized Cargo projects: `cargo fmt --all -- --check`, `cargo clippy --all-targets --all-features -- -D warnings`, `cargo test --all-targets --all-features`. Add boundary, invariant, failure and cross-repository contract tests.

## Current implementation (December 3, 2026)

A Rust 2024 in-memory journal with per-asset balance checks, checked amounts, staged postings and idempotency. Durable storage, typed asset identity and crash recovery remain future work.

Root Cargo manifest and local CI configuration are present on `main`. CI includes tracked Python-artifact rejection; execution and complete coverage are not established by this audit.


CI alignment: [PR #2](https://github.com/atto-holdings/ah-ledger.rs/pull/2) passed executed Python artifact, Rust formatting, Clippy, locked debug and release test steps and was merged. Local CI uses pinned checkout and disabled credential persistence. Shared workflow adoption and production readiness remain separate gates.

## Readiness

Development only. Use synthetic data and simulated funds; no production, custody, licensing or regulated-service claims until independently approved.

## Ownership and integration boundaries

Owns the authoritative append-only posting boundary. `ah-financial-core.rs` and `ah-currencies.rs` supply exact amounts and asset identity; accounts supplies account lifecycle; transactions requests postings; reconciliation compares external facts to journal entries. Product services must not directly mutate balances.

## Implementation baseline and next milestones

In-memory staged balanced postings and exact ordered idempotency are implemented; not crash-safe or persistent.

Add typed account and asset IDs, durable atomic storage, entity isolation, concurrency/overdraft controls, journal replay and reconciliation tests.

Keep the status and links current when a contract or milestone changes. All examples and tests must use synthetic data; no live financial operations.

## Engineering context and integration contract

**Layer:** Authoritative accounting. Transactions and domain services submit validated postings; accounts provide identity and reconciliation checks external facts. Atto actors cannot write balances directly.

### Representative scenario

A USD debit/credit pair nets to zero; a cross-asset imbalance or repeated conflicting ID must fail without changing balances.

### Next acceptance gate

Implement durable atomic journal, entity/asset typing, concurrent admission and crash/replay tests.

### Contribution and evidence

Keep the existing current-status section accurate. Review the [engineering charter](https://github.com/atto-holdings/.github/blob/main/AGENTS.md), [group architecture](https://github.com/atto-holdings/atto-holdings-docs) and [production gates](https://github.com/atto-holdings/ah-holdings/blob/main/PRODUCTION-GATES.md). This scenario is a target, not an assertion that it executes today. Changes must preserve privacy, explicit authorization and synthetic-only operation. No Python.

## PostgreSQL ledger reference milestone

[Merged PR #3](https://github.com/atto-holdings/ah-ledger.rs/pull/3) adds a separate PostgreSQL 16 simulation journal and balance model. [Design and constraints](POSTGRES-LEDGER.md); [executed CI](https://github.com/atto-holdings/ah-ledger.rs/actions/runs/47178500423). Ordered replay, checked i128 intermediate totals, per-asset conservation, late overflow rollback, competing operation IDs, integer validation and book isolation passed. Existing in-memory API remains unchanged. Native Rust driver, authenticated access, ledger/workflow atomic integration, account registry, and ledger-specific server-crash tests remain open.

## Atomic workflow integration milestone

[ah-storage.rs PR #5](https://github.com/atto-holdings/ah-storage.rs/pull/5) integrates the pinned ledger SQL migration with workflow resolution in one PostgreSQL transaction; [executed CI](https://github.com/atto-holdings/ah-storage.rs/actions/runs/47179387416) covers balanced posting, rollback on rejection, conflicting ledger IDs and exact replay. This is opt-in simulation integration, not an authenticated mandatory posting boundary. Native Rust adapter, domain validation and integrated-path crash qualification remain open.

## Restricted resolver and crash qualification

[ah-storage.rs PR #6](https://github.com/atto-holdings/ah-storage.rs/pull/6) adds a dedicated restricted financial-confirmation API and integrated PostgreSQL server crash/restart test. [Exact-head CI](https://github.com/atto-holdings/ah-storage.rs/actions/runs/47180595362) passed. The restricted login cannot directly mutate ledger tables or invoke the raw posting API; committed postings and workflow receipts survive server SIGKILL, while uncommitted changes roll back together. This guarantee is scoped to the simulation integration and role configuration; privileged administrators, receipt authentication and entity-level authorization remain outside it.

## Entity-scoped recorded financial plans

[ah-storage.rs PR #7](https://github.com/atto-holdings/ah-storage.rs/pull/7) replaces the old resolver grant with entity-scoped admission, dispatch, evidence and confirmation capabilities. A confirmer receives operation IDs rather than arbitrary postings, and the admitted plan is used for atomic journal resolution. [Executed CI](https://github.com/atto-holdings/ah-storage.rs/actions/runs/47181470960) verifies separate logins, replay and scope denial. Domain derivation of plans and external receipt verification remain required; no production authorization is claimed.

## Cross-organization finance collaboration

- **Design peer:** [atto-xo-accounting-ledger.rs](https://github.com/atto-xo/atto-xo-accounting-ledger.rs). Compare conservation per asset, atomicity, replay and conflicting idempotency keys; authoritative balances remain Holdings-owned.
- **Local integration:** Use the related repositories and ownership boundaries above as planned contracts, not as proof of existing imports.
- **[Questor Ledger](https://github.com/questor-ledger):** candidate for a design comparison; inventory and interfaces remain unverified.
- **Evidence:** Exchange reviewed synthetic fixtures and versioned contracts only, with source revisions, negative cases and executed results. Do not exchange customer records, secrets, licensed feeds or balance access. Collaboration is proposed, not implemented or production-qualified.
