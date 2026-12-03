# ah-platform-conformance.atto

Atto/Rust contract and backend conformance for Atto Holdings.

## Mission and ownership

Execute shared fixture scenarios against qualified Atto backends and compare observable outcomes with Rust reference implementations.

## Repository relationships

- [ah-platform-conformance.rs](https://github.com/atto-holdings/ah-platform-conformance.rs)
- [ah-contracts.atto](https://github.com/atto-holdings/ah-contracts.atto)
- [ah-platform-sandbox.atto](https://github.com/atto-holdings/ah-platform-sandbox.atto)
- [ah-atto-bridge.rs](https://github.com/atto-holdings/ah-atto-bridge.rs)

These are intended integration boundaries, not verified imports. Rust owns exact amounts, durable accounting and external adapters; Atto owns typed actor messages and lifecycle state.

## Initial milestone and acceptance criteria

Record exact compiler and source identities, reject skipped runs, compare errors, transitions, balances and replay behavior. Use sealed actor state, explicit transition errors and deterministic fixtures. Persist state and effect identity before acknowledging durable work; supervisor recovery must reconcile unknown outcomes rather than blindly repeat effects.

## Current status

Research-stage design; implementation and compiler/runtime qualification are not established by this README. No live funds, customer data, lending, custody or production credentials. No Python. Follow the [engineering charter](https://github.com/atto-holdings/.github/blob/main/AGENTS.md) and [architecture catalog](https://github.com/atto-holdings/atto-holdings-docs).
