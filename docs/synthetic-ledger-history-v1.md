# Synthetic ledger-history qualification v1

This extends the existing pinned Rust snapshot harness without changing the authoritative financial snapshots or introducing a new production service.

## Workloads

- Enumerate all 36 non-self synthetic transfers over three account IDs, two asset IDs and amounts 1, 3 and 5 minor units. Run every ordered pair (1,296 histories) with successful posting, identical retry and conflicting retry checks after each operation. Compare every balance against a separately maintained small integer oracle and check conservation per asset.
- Check staged rollback on a late i128 balance overflow, cross-asset imbalance, reuse of a failed operation ID and successful retry.
- Preserve the current ordered-posting identity contract: reordered postings are conflicting content, not an identical retry.

Run `cargo test --locked --test synthetic_ledger_histories` and the repository's complete debug/release CI. Counts are the intended test inventory until hosted logs confirm execution.

## Atto integration boundary

`ah-platform-conformance.atto` should consume an independently versioned synthetic fixture/oracle contract; it must not replace the Rust ledger or mutate authoritative balances. The first guest should compare observable statuses and simulated effects within a declared portable integer range. Full i128 monetary arithmetic and limit cases remain Rust-only until exact guest representation and checked conversion are verified. No truncation, floating-point substitution, or claims that passing a small integer subset covers the i128 domain.

Separate future fixtures must cover payment intent and authoritative receipt matching, durable idempotency, unknown outcomes, entity isolation, fencing, crash recovery and persisted timers. This in-memory snapshot model does not establish any of those properties, authorization of real operations, concurrent safety, or production readiness.

All examples are synthetic; no customer data, live funds, credentials or cross-organization private source transfers. No Python. Source and compiler identity, executed positive/negative tests, and distinct host and guest receipts are mandatory. See the engineering charter and production gates.
