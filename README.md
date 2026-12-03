# ah-policy-checker.rs

Rust-native engineering policy validation for Atto Holdings.

## Mission and ownership

Own deterministic checks of tracked source files, permitted language boundaries and release evidence. The charter defines the policy; this tool enforces a subset and reports failures explicitly. It must not claim to detect every possible embedded interpreter or security flaw.

## Repository relationships

- [Organization charter](https://github.com/atto-holdings/.github/blob/main/AGENTS.md) defines requirements.
- [ah-platform-infra](https://github.com/atto-holdings/ah-platform-infra) configures CI and deployment controls.
- [ah-platform-conformance.rs](https://github.com/atto-holdings/ah-platform-conformance.rs) supplies behavioral release evidence.

## Initial milestone and acceptance criteria

Reject tracked Python artifacts and source-language violations, distinguish designated Atto repos from Rust repos, reject ambiguous or unsupported inputs and test allowed/denied cases. Adopt in shared CI after independent review. Rust 2024 only, no Python.

## Current status

Case-insensitive tracked Python-artifact filename classifier; not source/runtime analysis. Rust 2024, locked dependencies and local pinned CI are merged in [PR #1](https://github.com/atto-holdings/ah-policy-checker.rs/pull/1). Its exact head passed the Python artifact check, formatting, Clippy and locked debug/release tests before merge. This is an initial simulation primitive, not the complete mission. No real funds, customer data or production credentials. Follow the [engineering charter](https://github.com/atto-holdings/.github/blob/main/AGENTS.md) and [architecture catalog](https://github.com/atto-holdings/atto-holdings-docs).

## Engineering context and integration contract

**Layer:** Engineering policy enforcement. The organization charter defines the rules; shared CI consumes deterministic Rust policy checks; repository owners provide release evidence.

### Representative scenario

Reject a tracked Python artifact, a forbidden source-language placement or a claimed successful check with missing evidence.

### Next acceptance gate

Add positive and negative fixtures, explicit diagnostic codes and qualification in a real shared-workflow caller. Document detection limits.

### Contribution and evidence

Keep the existing current-status section accurate. Review the [engineering charter](https://github.com/atto-holdings/.github/blob/main/AGENTS.md), [group architecture](https://github.com/atto-holdings/atto-holdings-docs) and [production gates](https://github.com/atto-holdings/ah-holdings/blob/main/PRODUCTION-GATES.md). This scenario is a target, not an assertion that it executes today. Changes must preserve privacy, explicit authorization and synthetic-only operation. No Python.

## Cross-organization finance collaboration

- **Design peer:** [atto-xo-conformance-tests](https://github.com/atto-xo/atto-xo-conformance-tests). Compare repository gates, fail-closed negative fixtures and actual executed verification evidence.
- **Local integration:** Use the related repositories and ownership boundaries above as planned contracts, not as proof of existing imports.
- **[Questor Ledger](https://github.com/questor-ledger):** candidate for a design comparison; inventory and interfaces remain unverified.
- **Evidence:** Exchange reviewed synthetic fixtures and versioned contracts only, with source revisions, negative cases and executed results. Do not exchange customer records, secrets, licensed feeds or balance access. Collaboration is proposed, not implemented or production-qualified.
