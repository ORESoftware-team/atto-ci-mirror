# ah-payment-engine.atto

Payment lifecycle actors for Atto Holdings.

## Mission and ownership

Own one logical payment lifecycle per ID: authorization, partial capture, settlement, reversal and refund. Rust owns durable balances and reservations.

## Repository relationships

- [ah-pay.rs](https://github.com/atto-holdings/ah-pay.rs)
- [ah-transactions.atto](https://github.com/atto-holdings/ah-transactions.atto)
- [ah-settlement.atto](https://github.com/atto-holdings/ah-settlement.atto)
- [ah-ledger.rs](https://github.com/atto-holdings/ah-ledger.rs)
- [ah-inbox-outbox.rs](https://github.com/atto-holdings/ah-inbox-outbox.rs)

These are intended integration boundaries, not verified imports. Rust owns exact amounts, durable accounting and external adapters; Atto owns typed actor messages and lifecycle state.

## Initial milestone and acceptance criteria

Test capture/refund bounds, duplicate messages, expiration, unknown external outcomes and crash replay. Use sealed actor state, explicit transition errors and deterministic fixtures. Persist state and effect identity before acknowledging durable work; supervisor recovery must reconcile unknown outcomes rather than blindly repeat effects.

## Current status

The [payment lifecycle contract](PAYMENT-LIFECYCLE.md) defines checked amount bounds, command identity, uncertain effects, and twelve acceptance scenarios. The [bounded amount reducer](src/amount_reducer.atto) is merged in [PR #1](https://github.com/atto-holdings/ah-payment-engine.atto/pull/1); [270 actual compiled guest decisions matched Rust](https://github.com/atto-holdings/ah-payment-engine.atto/actions/runs/47175929266). See [AMOUNT-PARITY.md](AMOUNT-PARITY.md). Full actor execution and durable recovery remain unqualified. No live funds, customer data, lending, custody or production credentials. No Python. Follow the [engineering charter](https://github.com/atto-holdings/.github/blob/main/AGENTS.md) and [architecture catalog](https://github.com/atto-holdings/atto-holdings-docs).

## Engineering context and integration contract

**Layer:** Payment actor lifecycle. Rust ledger and Pay own financial effects; settlement and reconciliation supply authoritative evidence; persistence and outbox preserve pending intent.

### Representative scenario

A partial capture times out after admission; the actor recovers its operation identity and reconciles before any further conflicting request.

### Next acceptance gate

Execute all twelve PAYMENT-LIFECYCLE.md scenarios against pinned Rust and Atto implementations; reject over-capture and duplicate effects.

### Contribution and evidence

Keep the existing current-status section accurate. Review the [engineering charter](https://github.com/atto-holdings/.github/blob/main/AGENTS.md), [group architecture](https://github.com/atto-holdings/atto-holdings-docs) and [production gates](https://github.com/atto-holdings/ah-holdings/blob/main/PRODUCTION-GATES.md). This scenario is a target, not an assertion that it executes today. Changes must preserve privacy, explicit authorization and synthetic-only operation. No Python.

## Rust reference implementation evidence

The Rust reference reducer is now merged in [ah-pay.rs PR #2](https://github.com/atto-holdings/ah-pay.rs/pull/2) with [executed CI](https://github.com/atto-holdings/ah-pay.rs/actions/runs/47174035100). It provides a baseline for checked payment transitions and uncertainty/replay scenarios. The crash scenario is only modeled in memory, not backed by durable storage. The bounded amount reducer now has executed cross-language comparison evidence; actor lifecycle and durable recovery equivalence remain unverified.

## Signed Rust payment storage integration

[ah-storage.rs PR #9](https://github.com/atto-holdings/ah-storage.rs/pull/9) now exercises a synthetic payment plan, real Ed25519 evidence verification using a test-only provider, separate scoped PostgreSQL logins, rollback, writer fencing and exact replay in a single Rust integration harness. [Executed CI](https://github.com/atto-holdings/ah-storage.rs/actions/runs/47185431568). This supplies a future host-side integration target for the Atto payment actor; it is not Atto guest execution, a production verification provider, an authenticated database evidence API or an actual payment service. Existing guest conformance work is separate.

## Definitive failure persistence contract

The scoped PostgreSQL prototype now implements [definitive rejected effect resolution](https://github.com/atto-holdings/ah-storage.rs/pull/10) with [executed database evidence](https://github.com/atto-holdings/ah-storage.rs/actions/runs/47186882650). A trusted evidence service binds a terminal decision to the original operation, and the storage layer commits the prebound rejection state and receipt without the positive posting plan. A timeout is not a terminal decision; preserve uncertainty. A rejected new effect does not cancel or release unrelated existing reservations. This is a Rust/SQL boundary, not an executed durable Atto actor or cryptographically verified negative-receipt integration.

## Cross-organization finance collaboration

- **Design peer:** [atto-xo-execution-engine.rs](https://github.com/atto-xo/atto-xo-execution-engine.rs). Compare durable effect identity, independent authorization and uncertain-outcome reconciliation.
- **Local integration:** Use the related repositories and ownership boundaries above as planned contracts, not as proof of existing imports.
- **[Questor Ledger](https://github.com/questor-ledger):** candidate for a design comparison; inventory and interfaces remain unverified.
- **Evidence:** Exchange reviewed synthetic fixtures and versioned contracts only, with source revisions, negative cases and executed results. Do not exchange customer records, secrets, licensed feeds or balance access. Collaboration is proposed, not implemented or production-qualified.
