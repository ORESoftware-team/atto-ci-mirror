# Scalar guest qualification v0

The first guest pilot is intentionally narrow: compile a fixed synthetic remaining-authorization calculation using a freshly built public Atto Rust/Wasm compiler, execute the actual Wasm export with no imports, and require an unbound-name negative to fail without emitting an artifact.

Compiler source: [atto-source.rs at 2ac74249689f1129dc4e9b932a39b21b848d3ab8](https://github.com/atto-lang/atto-source.rs/tree/2ac74249689f1129dc4e9b932a39b21b848d3ab8). The CI fetches exactly this public commit and records its resolved tree, Rust toolchain, compiler binary hash, fixture hashes, Wasm hash and actual executed results. Node is used solely as the Wasm test runner in CI, not as a product implementation. No private source, secrets, customer information or live funds are transferred.

This is a bounded scalar smoke test, not a payment reducer, actor runtime, message/receipt or Rust/Atto parity proof. The positive result 400 is the small exact subtraction 1000 - 600; the negative checks E_UNBOUND rather than accepting an arbitrary compiler failure. Qualification remains NOT_EXECUTED until the exact-head job logs show both cases ran and passed. Other guest features and all other backends remain unqualified.
