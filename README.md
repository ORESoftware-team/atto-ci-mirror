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
