# Bounded scalar differential v1

Four compiled Atto/Wasm guests compare exact integer expressions with a separately compiled Rust 2024 checked-arithmetic reference. The cases are debit 750, credit 250, conservation 1000 and signed delta -750. Existing E_UNBOUND negative remains required. CI records source, artifact and compiler identities. This does not exercise actors, storage, message transport, authoritative ledger or i128 parity; it is a prerequisite only. No live financial operations. Status: candidate; require exact-head executed CI before qualification.
