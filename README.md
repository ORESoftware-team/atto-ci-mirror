# .github

Organization-wide engineering policy, shared CI and contribution standards.

## Mission and scope

Define Rust 2024, no-Python, review, reproducibility and release gates. This is an Atto Holdings engineering repository in the **Governance** layer. The objectives here describe the intended architecture, not a claim that features are implemented or production-ready.

## How this repository fits

- Organization standards and architecture: [atto-holdings-docs](https://github.com/atto-holdings/atto-holdings-docs).
- Related repositories: [atto-holdings-docs](https://github.com/atto-holdings/atto-holdings-docs), [ah-holdings](https://github.com/atto-holdings/ah-holdings), [atto-holdings.github.io](https://github.com/atto-holdings/atto-holdings.github.io), [ah-platform-infra](https://github.com/atto-holdings/ah-platform-infra).
- Product consumers and integration boundaries: [ah-bank.rs](https://github.com/atto-holdings/ah-bank.rs), [ah-financial.rs](https://github.com/atto-holdings/ah-financial.rs), [ah-pay.rs](https://github.com/atto-holdings/ah-pay.rs), [ah-wealth.rs](https://github.com/atto-holdings/ah-wealth.rs), [ah-platform-conformance.rs](https://github.com/atto-holdings/ah-platform-conformance.rs).

These are planned collaboration boundaries; a link does not assert an existing Cargo dependency. Shared financial invariants belong in the foundational crates, not duplicated in product adapters.

## Engineering and verification

Rust 2024 is the required edition for Rust code; no Python source, scripts or tooling. Use checked arithmetic, explicit errors and deterministic tests. For initialized Cargo projects, run `cargo fmt --all -- --check`, `cargo clippy --all-targets --all-features -- -D warnings` and `cargo test --all-targets --all-features`. Add invariant/property tests and cross-repository contract tests as implementation grows. Documentation and infrastructure repositories follow the applicable organization checks.

## Readiness

Development-stage repository. Do not treat it as a licensed financial service, production deployment or approved custody/payment system. Use synthetic data and simulated funds until the appropriate security, operational and regulatory gates are independently satisfied.
