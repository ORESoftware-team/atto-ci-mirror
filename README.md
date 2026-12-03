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
