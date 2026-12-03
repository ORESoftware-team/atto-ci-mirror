# ah-fault-injection.rs

Deterministic failure simulation for Atto Holdings.

## Mission and ownership

Own reproducible fault schedules for simulated operations; no production fault controls.

## Repository relationships

- [ah-platform-sandbox.rs](https://github.com/atto-holdings/ah-platform-sandbox.rs)
- [ah-platform-conformance.rs](https://github.com/atto-holdings/ah-platform-conformance.rs)
- [ah-actor-recovery.atto](https://github.com/atto-holdings/ah-actor-recovery.atto)
- [ah-storage.rs](https://github.com/atto-holdings/ah-storage.rs)

These are planned integration boundaries, not necessarily current Cargo dependencies. Keep domain validation separate from external adapters.

## Initial milestone and acceptance criteria

Model interruption, dropped acknowledgments, replay, reordered delivery and stale writers; record seed and exact scenario. Use Rust 2024, explicit errors, checked arithmetic where applicable, and meaningful unit, negative and integration tests. No Python.

## Current status

Deterministic one-shot simulation fault schedule. Rust 2024, locked dependencies and local pinned CI are merged in [PR #1](https://github.com/atto-holdings/ah-fault-injection.rs/pull/1). Its exact head passed the Python artifact check, formatting, Clippy and locked debug/release tests before merge. This is an initial simulation primitive, not the complete mission. No real funds, customer data or production credentials. Follow the [engineering charter](https://github.com/atto-holdings/.github/blob/main/AGENTS.md) and [architecture catalog](https://github.com/atto-holdings/atto-holdings-docs).

## Engineering context and integration contract

**Layer:** Deterministic failure simulation. Storage, actor recovery, messaging and conformance consume synthetic fault schedules; no production fault controls are exposed.

### Representative scenario

Interrupt a payment after intent commit but before acknowledgement; replay the same seeded failure and compare the final journal with the reference.

### Next acceptance gate

Define reproducible fault points, event ordering, seed provenance and tests for crash, delay, duplication and stale writers.

### Contribution and evidence

Keep the existing current-status section accurate. Review the [engineering charter](https://github.com/atto-holdings/.github/blob/main/AGENTS.md), [group architecture](https://github.com/atto-holdings/atto-holdings-docs) and [production gates](https://github.com/atto-holdings/ah-holdings/blob/main/PRODUCTION-GATES.md). This scenario is a target, not an assertion that it executes today. Changes must preserve privacy, explicit authorization and synthetic-only operation. No Python.

## Payment interruption conformance harness

The test in `tests/payment_recovery.rs` composes exact source snapshots of the Rust payment reducer and inbox/outbox reference journal with the existing deterministic fault schedule. It exercises three logical interruption boundaries and an uninterrupted control: after dispatch admission, after the synthetic provider effect, and after payment resolution before outbox confirmation. The provider is a test oracle, not an external adapter. The test rejects redispatch and verifies the captured total against the simulated effect count. Source blobs are pinned in [SNAPSHOTS.sha](SNAPSHOTS.sha) and checked in CI.

This is sequential in-memory composition, not atomic cross-component persistence, authenticated evidence, process death, or an external exactly-once guarantee. In particular, pre-dispatch recovery and the atomic coupling of payment state with outbox commit remain open. A real database-backed harness must exercise those boundaries separately.

### Snapshot provenance

- [atto-holdings/ah-pay.rs/src/payment.rs at b7d2bf841342](https://github.com/atto-holdings/ah-pay.rs/blob/b7d2bf8413422698dc80d97cac762ff9085cad3d/src/payment.rs) — blob `643fa7f985e1ad0376fedab5969c51188beb69bf`.
- [atto-holdings/ah-inbox-outbox.rs/src/lib.rs at 768933067e01](https://github.com/atto-holdings/ah-inbox-outbox.rs/blob/768933067e01f6a6d98823ec4eddea2e44d6adb3/src/lib.rs) — blob `5f21134cdefb4a00160b6e4a0825cad5fc35121d`.
- [atto-holdings/ah-inbox-outbox.rs/src/journal.rs at 768933067e01](https://github.com/atto-holdings/ah-inbox-outbox.rs/blob/768933067e01f6a6d98823ec4eddea2e44d6adb3/src/journal.rs) — blob `a84acd45d2baa36ff3c61a78c163d144da1ba889`.

## Cross-organization finance collaboration

- **Design peer:** [atto-xo-chaos-tests](https://github.com/atto-xo/atto-xo-chaos-tests). Compare deterministic interruption, restart and ambiguous-effect scenarios using synthetic inputs.
- **Local integration:** Use the related repositories and ownership boundaries above as planned contracts, not as proof of existing imports.
- **[Questor Ledger](https://github.com/questor-ledger):** candidate for a design comparison; inventory and interfaces remain unverified.
- **Evidence:** Exchange reviewed synthetic fixtures and versioned contracts only, with source revisions, negative cases and executed results. Do not exchange customer records, secrets, licensed feeds or balance access. Collaboration is proposed, not implemented or production-qualified.
