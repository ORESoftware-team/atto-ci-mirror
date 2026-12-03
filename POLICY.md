# Atto Holdings engineering policy

This policy applies to all engineering repositories and all changes, including tests, scripts, and CI.

## Language and reproducibility

- Rust edition 2024 is required for Rust crates. No Python source, scripts, runtimes, package management or CI tooling. Static HTML/CSS and declarative configuration are permitted where appropriate. Shell may be used only as minimal build/CI glue.
- Commit Cargo.lock for reproducible internal builds; pin the supported toolchain and run formatting, Clippy with warnings denied, and locked tests. Use reviewed dependencies; never commit secrets.
- Default to safe Rust. Any proposed exception requires explicit security review, a documented safety contract and dedicated verification.

## Financial and security invariants

- Use checked, exact monetary arithmetic and explicit scale, currency/asset identity and rounding. Never use binary floating point to represent money.
- Ledger postings must balance per asset, be atomic, idempotent and auditable; failures must not partially mutate balances.
- Authentication and authorization are separate. Default deny; enforce tenant, resource, subject and action boundaries. Keep private keys under user control for non-custodial wallets.
- Use synthetic data and simulated funds. No live deposits, lending, payment rails, investment or custody operations are authorized by this policy.

## Verification and release

- Include positive, negative, overflow, retry and isolation tests. Add property tests, independent reference models and formal proofs where feasible; identify bounds and limitations.
- Integrate shared domain contracts by verified dependency revisions, not untracked copies. Verify source identities for temporary snapshots.
- Require meaningful executed checks for the exact candidate revision before merging code; skipped, missing or zero-step runs do not count.
- Production readiness requires independent security review, threat models, dependency and secret scans, recovery exercises, operational ownership and relevant legal/regulatory approvals. Passing CI is not production approval.

## Documentation

Every repository must explain its purpose, boundaries, relationships, current capabilities and verification procedure. See [architecture catalog](https://github.com/atto-holdings/atto-holdings-docs).
