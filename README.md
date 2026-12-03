# ah-wealth.rs

Atto Wealth product orchestration for Atto Holdings.

## Mission and scope

Coordinate portfolio and investment workflows with risk and suitability boundaries; no investment-service claims. These are target capabilities, not a claim of current implementation.

## Repository relationships

- [ah-portfolio.rs](https://github.com/atto-holdings/ah-portfolio.rs)
- [ah-investments.rs](https://github.com/atto-holdings/ah-investments.rs)
- [ah-wealth-risk.rs](https://github.com/atto-holdings/ah-wealth-risk.rs)
- [ah-assets.rs](https://github.com/atto-holdings/ah-assets.rs)

Organization policy: [.github](https://github.com/atto-holdings/.github). Architecture: [atto-holdings-docs](https://github.com/atto-holdings/atto-holdings-docs). These links describe intended boundaries, not necessarily existing Cargo dependencies.

## Engineering and verification

Rust 2024; no Python source, scripts or tooling. For initialized Cargo projects: `cargo fmt --all -- --check`, `cargo clippy --all-targets --all-features -- -D warnings`, `cargo test --all-targets --all-features`. Add boundary, invariant, failure and cross-repository contract tests.

## Current implementation (December 3, 2026)

Simulation-only wealth capability gate, denying live trading and custody. The Rust 2024 crate, committed lockfile and local CI are on `main` via [PR #1](https://github.com/atto-holdings/ah-wealth.rs/pull/1). The exact PR head passed the tracked Python-artifact check, Rust formatting, Clippy and locked debug/release tests before merge. This is an initial simulation-only primitive; it does not implement the entire mission or prove production readiness.

## Readiness

Development only. Use synthetic data and simulated funds; no production, custody, licensing or regulated-service claims until independently approved.

## Ownership and integration boundaries

Orchestrates portfolio visibility and diversification; portfolio computes positions, investments supplies external instrument records, assets defines identifiers, wealth-risk measures exposure; ledger owns financial obligations.

## Implementation baseline and next milestones

Design target: wealth software, not regulated advice, custody or investment execution.

Build synthetic multi-currency portfolio dashboards, transparent valuation timestamps and concentration reports; add suitability and legal gates before any advisory service.

Keep the status and links current when a contract or milestone changes. All examples and tests must use synthetic data; no live financial operations.

## Engineering context and integration contract

**Layer:** Wealth product orchestration. Portfolio and investment adapters supply positions; wealth risk and FX provide analytics; Atto portfolio tracks events.

### Representative scenario

A stale price is displayed as stale rather than presented as current net worth.

### Next acceptance gate

Build a synthetic multi-currency portfolio view with explicit valuation provenance and no live advice or trading.

### Contribution and evidence

Keep the existing current-status section accurate. Review the [engineering charter](https://github.com/atto-holdings/.github/blob/main/AGENTS.md), [group architecture](https://github.com/atto-holdings/atto-holdings-docs) and [production gates](https://github.com/atto-holdings/ah-holdings/blob/main/PRODUCTION-GATES.md). This scenario is a target, not an assertion that it executes today. Changes must preserve privacy, explicit authorization and synthetic-only operation. No Python.

## Cross-organization finance collaboration

- **Design peer:** [atto-xo-portfolio.rs](https://github.com/atto-xo/atto-xo-portfolio.rs). Compare allocation and valuation provenance while keeping advice and actual customer operations separate.
- **Local integration:** Use the related repositories and ownership boundaries above as planned contracts, not as proof of existing imports.
- **[Questor Ledger](https://github.com/questor-ledger):** candidate for a design comparison; inventory and interfaces remain unverified.
- **Evidence:** Exchange reviewed synthetic fixtures and versioned contracts only, with source revisions, negative cases and executed results. Do not exchange customer records, secrets, licensed feeds or balance access. Collaboration is proposed, not implemented or production-qualified.
