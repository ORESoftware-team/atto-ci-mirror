# Scope

Simulation and test-only copies of exact upstream Rust source; these are not independent production forks. No credentials or external access required for CI. Refresh the source and manifests together from approved upstream commits. No persistent state, authenticated sessions, real funds, or live services. Snapshot checks confirm local Git blob identity, not remote provenance during CI.

- ah-financial-core.rs 52ab5ab6216bbef07d484e5e28a48bdad9f6a511 src/lib.rs blob 7e9982f3064a00a62f756365ac9820316dc415c4
- ah-ledger.rs bc09d99a95a6d35d9d4fd8f5e31548879110f6d8 src/lib.rs blob e150e6a2c1d13ea695fa98c8f6c86527a965cf84
- ah-lending.rs ac1724391fb37a70059545dabfcdf3bdefd2eced src/lib.rs blob 6a142f150c236357088122c539b5ed47cfae3ecd
- ah-authorization.rs 6f311baa2e302abc07b6354dd74ffdd25be64c35 src/lib.rs blob d4eece645da9e8d8067b1147797d83d0a05adf11

## Candidate canonical identity integration

- ah-currencies.rs 9e27d3cd7ce11a2278c2e0d1c512af57d30ff555 src/lib.rs blob 8640d6e418d17241f7024c57e43886c9b9f6ddfd
- ah-assets.rs 37d7d9aabfbcaab57caea8d18360c72b5c40db70 src/lib.rs blob 5f0bd98d96729cdf8ab3c976cb71420ab7b93eb4

Currencies is an unmerged dependency candidate ([PR #3](https://github.com/atto-holdings/ah-currencies.rs/pull/3)); this conformance branch must not land until that dependency is reviewed, merged and its source blob verified. Assets is a pinned main commit. Legacy fiat mapping is test-only; unqualified Bitcoin is rejected rather than guessed. This does not migrate the production money or ledger types, introduce a runtime adapter, or enforce metadata precision at all future registration boundaries.

## Typed money candidate

The financial source is pinned to the unmerged [typed money PR #7](https://github.com/atto-holdings/ah-financial-core.rs/pull/7), including its parent ratio stack. Block landing until the exact upstream source blob is on main and the parent currency/conformance changes land. This tests concrete currency AssetId against IdentifiedMoney and metadata snapshots; not a migration of authoritative ledger storage. The upstream integration-test fixture files are not vendored here; their own CI remains required.

## Typed ledger candidate

Pinned to unmerged ledger #4. Exercises canonical typed money and entity-scoped accounting together. Block landing until ledger #4 and the parent conformance stack land and exact source blobs match. In-memory only: no durable journal, spendable funds, authorization or cross-entity transfers.
