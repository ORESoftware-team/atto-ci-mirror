# Scope

Simulation and test-only copies of exact upstream Rust source; these are not independent production forks. No credentials or external access required for CI. Refresh the source and manifests together from approved upstream commits. No persistent state, authenticated sessions, real funds, or live services. Snapshot checks confirm local Git blob identity, not remote provenance during CI.

- ah-financial-core.rs 47987534ac561d4572f4b785e9315cbf09cc9596 src/lib.rs blob 6dc5b4a0f11737da2d3d913aba90ecd5bfed0a06
- ah-ledger.rs 7460f9d85ef4492f2173cd86e194f3c10a57df93 src/lib.rs blob f90e7e4f6a9f0939eff33e1c28840826abf67477
- ah-lending.rs ac1724391fb37a70059545dabfcdf3bdefd2eced src/lib.rs blob 6a142f150c236357088122c539b5ed47cfae3ecd
- ah-authorization.rs 6f311baa2e302abc07b6354dd74ffdd25be64c35 src/lib.rs blob d4eece645da9e8d8067b1147797d83d0a05adf11

## Candidate canonical identity integration

- ah-currencies.rs 9e27d3cd7ce11a2278c2e0d1c512af57d30ff555 src/lib.rs blob 8640d6e418d17241f7024c57e43886c9b9f6ddfd
- ah-assets.rs 37d7d9aabfbcaab57caea8d18360c72b5c40db70 src/lib.rs blob 5f0bd98d96729cdf8ab3c976cb71420ab7b93eb4

Currencies is an unmerged dependency candidate ([PR #3](https://github.com/atto-holdings/ah-currencies.rs/pull/3)); this conformance branch must not land until that dependency is reviewed, merged and its source blob verified. Assets is a pinned main commit. Legacy fiat mapping is test-only; unqualified Bitcoin is rejected rather than guessed. This does not migrate the production money or ledger types, introduce a runtime adapter, or enforce metadata precision at all future registration boundaries.
