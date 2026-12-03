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

Research-stage design; implementation and CI coverage are not established by this README. No real funds, customer data or production credentials. Follow the [engineering charter](https://github.com/atto-holdings/.github/blob/main/AGENTS.md) and [architecture catalog](https://github.com/atto-holdings/atto-holdings-docs).
