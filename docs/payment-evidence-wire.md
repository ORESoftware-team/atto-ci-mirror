# Payment/evidence canonical wire conformance

The test compares the real Rust planner's canonical bytes with the exact plan bytes in the cryptography crate's Ed25519 signed fixture. The upstream cryptography CI actually verifies the signature and tamper-negative cases; this test checks interoperability of the two upstream commits, not signature verification itself. The pinned modules are test-only snapshots, not production forks. No live funds, database dispatch or authenticated network evidence.

- atto-holdings/ah-pay.rs 97748af77d606943f5d52312fc13921f6d04e486 src/payment.rs → snapshots/payment_evidence/payment.rs, blob 643fa7f985e1ad0376fedab5969c51188beb69bf
- atto-holdings/ah-pay.rs 97748af77d606943f5d52312fc13921f6d04e486 src/planning.rs → snapshots/payment_evidence/planning.rs, blob 4194736f2f4a9decc4552e8a852231f7efdea0f8
- atto-holdings/ah-crypto.rs 123fc61595978f0a1297594c47dfa024f9ee79d5 tests/evidence.rs → snapshots/payment_evidence/evidence_fixture.rs, blob 4cc05cce69615c6e3a2c5cd159ed597be3fb941b

Source evidence: [payment CI](https://github.com/atto-holdings/ah-pay.rs/actions/runs/47182759126), [crypto CI](https://github.com/atto-holdings/ah-crypto.rs/actions/runs/47183208013). Refresh snapshots and identity manifest together; the planner, fixture and cryptographic test must remain compatible.
