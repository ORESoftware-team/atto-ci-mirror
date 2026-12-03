# ah-escrow.rs

Escrow accounting and reservation primitives for Atto Holdings.

## Mission and ownership

Own checked funded/released/refunded totals and durable reservation invariants; Atto coordinates lifecycle.

## Repository relationships

- [ah-escrow.atto](https://github.com/atto-holdings/ah-escrow.atto)
- [ah-ledger.rs](https://github.com/atto-holdings/ah-ledger.rs)
- [ah-financial-core.rs](https://github.com/atto-holdings/ah-financial-core.rs)
- [ah-idempotency.rs](https://github.com/atto-holdings/ah-idempotency.rs)

These are planned integration boundaries, not necessarily current Cargo dependencies. Keep domain validation separate from external adapters.

## Initial milestone and acceptance criteria

Test over-release, duplicate release, conflicting requests and atomic ledger integration. Use Rust 2024, explicit errors, checked arithmetic where applicable, and meaningful unit, negative and integration tests. No Python.

## Current status

Simulation escrow lifecycle; no funds held or released. Rust 2024, locked dependencies and local pinned CI are merged in [PR #1](https://github.com/atto-holdings/ah-escrow.rs/pull/1). Its exact head passed the Python artifact check, formatting, Clippy and locked debug/release tests before merge. This is an initial simulation primitive, not the complete mission. No real funds, customer data or production credentials. Follow the [engineering charter](https://github.com/atto-holdings/.github/blob/main/AGENTS.md) and [architecture catalog](https://github.com/atto-holdings/atto-holdings-docs).

## Engineering context and integration contract

**Layer:** Authoritative escrow constraints. Financial core and ledger own checked monetary effects; Atto escrow coordinates release and refund workflows.

### Representative scenario

Two competing releases of 60 units against a 100-unit reservation cannot both succeed.

### Next acceptance gate

Model checked funded/released/refunded amounts, idempotent posting and durable reservation concurrency.

### Contribution and evidence

Keep the existing current-status section accurate. Review the [engineering charter](https://github.com/atto-holdings/.github/blob/main/AGENTS.md), [group architecture](https://github.com/atto-holdings/atto-holdings-docs) and [production gates](https://github.com/atto-holdings/ah-holdings/blob/main/PRODUCTION-GATES.md). This scenario is a target, not an assertion that it executes today. Changes must preserve privacy, explicit authorization and synthetic-only operation. No Python.

## Cross-organization finance collaboration

- **Design peer:** [atto-xo-order-management.rs](https://github.com/atto-xo/atto-xo-order-management.rs). Compare conditional financial intent, timeout and idempotent release/cancellation semantics.
- **Local integration:** Use the related repositories and ownership boundaries above as planned contracts, not as proof of existing imports.
- **[Questor Ledger](https://github.com/questor-ledger):** candidate for a design comparison; inventory and interfaces remain unverified.
- **Evidence:** Exchange reviewed synthetic fixtures and versioned contracts only, with source revisions, negative cases and executed results. Do not exchange customer records, secrets, licensed feeds or balance access. Collaboration is proposed, not implemented or production-qualified.
