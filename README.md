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

The first bounded scalar Rust/Wasm guest qualification is merged in [PR #1](https://github.com/atto-holdings/ah-platform-conformance.atto/pull/1). [Executed CI](https://github.com/atto-holdings/ah-platform-conformance.atto/actions/runs/47174262261) rebuilt a pinned compiler, ran a synthetic arithmetic guest returning 400, and rejected an unbound name with E_UNBOUND and no artifact. See [SCALAR-GUEST.md](SCALAR-GUEST.md) for provenance. Actor execution, other backends and Rust/Atto financial contract equivalence remain unqualified. No live funds, customer data, lending, custody or production credentials. No Python. Follow the [engineering charter](https://github.com/atto-holdings/.github/blob/main/AGENTS.md) and [architecture catalog](https://github.com/atto-holdings/atto-holdings-docs).

## Engineering context and integration contract

**Layer:** Cross-language guest assurance. Rust conformance supplies reference results; contracts and bridge define wire compatibility; sandbox provides deterministic actor scenarios.

### Representative scenario

Run an identical synthetic payment history through Rust and qualified Atto backends and compare transitions, errors and financial effects.

### Next acceptance gate

Pin compiler and guest source identities; execute positive and negative scenarios and report unsupported backends explicitly.

### Contribution and evidence

Keep the existing current-status section accurate. Review the [engineering charter](https://github.com/atto-holdings/.github/blob/main/AGENTS.md), [group architecture](https://github.com/atto-holdings/atto-holdings-docs) and [production gates](https://github.com/atto-holdings/ah-holdings/blob/main/PRODUCTION-GATES.md). This scenario is a target, not an assertion that it executes today. Changes must preserve privacy, explicit authorization and synthetic-only operation. No Python.

## Cross-organization finance collaboration

- **Design peer:** [atto-xo-conformance-tests](https://github.com/atto-xo/atto-xo-conformance-tests). Compare synthetic golden cases, cross-language contracts and exact-revision executed evidence.
- **Local integration:** Use the related repositories and ownership boundaries above as planned contracts, not as proof of existing imports.
- **[Questor Ledger](https://github.com/questor-ledger):** candidate for a design comparison; inventory and interfaces remain unverified.
- **Evidence:** Exchange reviewed synthetic fixtures and versioned contracts only, with source revisions, negative cases and executed results. Do not exchange customer records, secrets, licensed feeds or balance access. Collaboration is proposed, not implemented or production-qualified.
