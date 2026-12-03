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

The [payment lifecycle contract](PAYMENT-LIFECYCLE.md) defines checked amount bounds, command identity, uncertain effects, and twelve acceptance scenarios. No executable Atto source or guest execution is claimed; implementation and compiler/backend qualification are next. No live funds, customer data, lending, custody or production credentials. No Python. Follow the [engineering charter](https://github.com/atto-holdings/.github/blob/main/AGENTS.md) and [architecture catalog](https://github.com/atto-holdings/atto-holdings-docs).
