# Scalar guest qualification v0

The first guest pilot is intentionally narrow: compile a fixed synthetic remaining-authorization calculation using a freshly built public Atto Rust/Wasm compiler, execute the actual Wasm export with no imports, and require an unbound-name negative to fail without emitting an artifact.

Compiler source: [atto-source.rs at 2ac74249689f1129dc4e9b932a39b21b848d3ab8](https://github.com/atto-lang/atto-source.rs/tree/2ac74249689f1129dc4e9b932a39b21b848d3ab8). The CI fetches exactly this public commit and records its resolved tree, Rust toolchain, compiler binary hash, fixture hashes, Wasm hash and actual executed results. Node is used solely as the Wasm test runner in CI, not as a product implementation. No private source, secrets, customer information or live funds are transferred.

This is a bounded scalar smoke test, not a payment reducer, actor runtime, message/receipt or Rust/Atto parity proof. The positive result 400 is the small exact subtraction 1000 - 600; the negative checks E_UNBOUND rather than accepting an arbitrary compiler failure. The bounded scalar qualification passed in [PR #1](https://github.com/atto-holdings/ah-platform-conformance.atto/pull/1) and [executed CI run 47174262261](https://github.com/atto-holdings/ah-platform-conformance.atto/actions/runs/47174262261). Other guest features and all other backends remain unqualified.

## Executed evidence — December 3, 2026

- Candidate head: `b3c0603b9ce382cde01094452570146c4fb2728e`; checked-out synthetic PR merge commit: `6a639e8c403ed3b9c3dece53eb1b803fde2f3411`.
- Compiler commit: `2ac74249689f1129dc4e9b932a39b21b848d3ab8`; compiler tree: `1af03dad888cd661f5f39af68401b222b4b3447e`.
- Compiler binary SHA-256: `6d2b68b7554000755eb30ad8b492aad7a1599e19f1745f2a87168d1c083627ae`.
- Positive source SHA-256: `cd38e376e82d07b3101c49a18b1ac13b7f900ee5cebe54f1be6a8ff8ab73c107`.
- Negative source SHA-256: `00f241c64c0be3723697015de5d5cdaf89ffc0d758cfc1adb9da13f5aea6d1b9`.
- Guest artifact SHA-256: `0230d8e73f1b2d338de87e87135cb57ea7db28001921c8daedc0a3351f9c07de`.
- Rust 1.85.1, Node 24.22.3. Positive: main=400, panic_code=0, no imports. Negative: E_UNBOUND, exit 1, no artifact.
- Merged commit: `69c00fb6c3112eeee511f40f374fba1e7150097f`.

No broader actor, storage, financial or multi-backend qualification follows from this receipt.
