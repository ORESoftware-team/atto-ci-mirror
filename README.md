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

Research-stage design; implementation and CI coverage are not established by this README. No live financial services or production credentials. See the [architecture catalog](https://github.com/atto-holdings/atto-holdings-docs).
