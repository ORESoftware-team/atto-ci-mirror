# ah-observability.rs

Structured service observability for Atto Holdings.

## Mission and ownership

Own correlation identifiers and redacted diagnostics, metrics and tracing; audit remains separately authoritative.

## Repository relationships

- [ah-platform-infra](https://github.com/atto-holdings/ah-platform-infra)
- [ah-audit.rs](https://github.com/atto-holdings/ah-audit.rs)
- [ah-security.rs](https://github.com/atto-holdings/ah-security.rs)
- [ah-financial-supervisor.atto](https://github.com/atto-holdings/ah-financial-supervisor.atto)

These are planned integration boundaries, not necessarily current Cargo dependencies. Keep domain validation separate from external adapters.

## Initial milestone and acceptance criteria

Define structured event fields, secret redaction, bounded labels and simulated failure traces. Use Rust 2024, explicit errors, checked arithmetic where applicable, and meaningful unit, negative and integration tests. No Python.

## Current status

Checked aggregate outcome counters without payloads or identities. Rust 2024, locked dependencies and local pinned CI are merged in [PR #1](https://github.com/atto-holdings/ah-observability.rs/pull/1). Its exact head passed the Python artifact check, formatting, Clippy and locked debug/release tests before merge. This is an initial simulation primitive, not the complete mission. No real funds, customer data or production credentials. Follow the [engineering charter](https://github.com/atto-holdings/.github/blob/main/AGENTS.md) and [architecture catalog](https://github.com/atto-holdings/atto-holdings-docs).

## Engineering context and integration contract

**Layer:** Operational diagnostics. Infrastructure consumes metrics and traces; supervisors report failures; audit remains the separate authoritative evidence store.

### Representative scenario

A synthetic timeout is traceable by correlation ID without exposing secrets or sensitive payloads.

### Next acceptance gate

Define structured redacted events, bounded labels, failure diagnostics and negative leakage tests.

### Contribution and evidence

Keep the existing current-status section accurate. Review the [engineering charter](https://github.com/atto-holdings/.github/blob/main/AGENTS.md), [group architecture](https://github.com/atto-holdings/atto-holdings-docs) and [production gates](https://github.com/atto-holdings/ah-holdings/blob/main/PRODUCTION-GATES.md). This scenario is a target, not an assertion that it executes today. Changes must preserve privacy, explicit authorization and synthetic-only operation. No Python.

## Cross-organization finance collaboration

- **Design peer:** [atto-xo-observability.rs](https://github.com/atto-xo/atto-xo-observability.rs). Compare correlation IDs, privacy-safe metrics and auditable financial workflow traces.
- **Local integration:** Use the related repositories and ownership boundaries above as planned contracts, not as proof of existing imports.
- **[Questor Ledger](https://github.com/questor-ledger):** candidate for a design comparison; inventory and interfaces remain unverified.
- **Evidence:** Exchange reviewed synthetic fixtures and versioned contracts only, with source revisions, negative cases and executed results. Do not exchange customer records, secrets, licensed feeds or balance access. Collaboration is proposed, not implemented or production-qualified.
