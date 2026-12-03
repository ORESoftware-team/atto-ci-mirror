# Bounded amount parity pilot

The checked-in Atto reducer predicts the selected amount after a successful synthetic receipt or returns -1 for rejection. The CI oracle exercises the actual Rust Payment.begin/resolve implementation, not a second formula written for the test. It covers six valid starting histories, five commands and nine signed small amounts, for 270 cases. Each guest is compiled from the same reducer with a literal-input wrapper, then executed with no imports. Expected results are never injected into guest source. The exact Rust reference source is vendored for CI from [ah-pay.rs commit ccd9f60](https://github.com/atto-holdings/ah-pay.rs/blob/ccd9f60c3a422af9fb751d420319d67041e36fd2/src/payment.rs), blob `643fa7f985e1ad0376fedab5969c51188beb69bf`; CI verifies its Git blob identity. Public compiler head and tree are pinned; Node is CI-only Wasm execution glue.

This subset assumes valid bounded state, one simulated successful receipt and a fresh operation identity. It tests amount decisions, not receipt authentication, idempotency, actor messages, overflow at i128 limits, actual ledger postings or durability. Rust remains authoritative. Status: bounded amount parity PASS in [merged PR #1](https://github.com/atto-holdings/ah-payment-engine.atto/pull/1) and [executed CI](https://github.com/atto-holdings/ah-payment-engine.atto/actions/runs/47175929266).

## Executed receipt — December 3, 2026

- 270/270 compiled guest decisions matched Rust: 55 accepted, 215 rejected.
- PR head: `feed6ab9d37d5af759334e44dfb9272ba63f4e2f`; CI merge checkout `43fcc04720eb64eb04847d19fde7a35a0ad79468`, tree `803c75f96498cb25b4d2273b3aca28df8d754d89`.
- Compiler commit `2ac74249689f1129dc4e9b932a39b21b848d3ab8`, tree `1af03dad888cd661f5f39af68401b222b4b3447e`, binary SHA-256 `6d2b68b7554000755eb30ad8b492aad7a1599e19f1745f2a87168d1c083627ae`.
- Guest source/artifact aggregate SHA-256: `5069a090269daa1af5e746599344eb82c738c55a8be4801aaa7ef51a96a9a7da`; Rust oracle output SHA-256: `e9ae0b453a83408694ea735e47f7e9690fc0c9760f24e38ceb37c4c63b812460`.
- Merged commit: `0fbb498abaa9c745caab1be65abc9f3dae811331`. No actor or durability parity claim.
