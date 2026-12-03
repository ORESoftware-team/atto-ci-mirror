# Bounded verification

Exhaustively enumerate 15 possible events at each of four positions (50,625 traces), compare the actual ledger against an independent fixed-array reference model after every prefix. Domain: two accounts, one asset, three IDs, amounts -2 through 2, sequential calls. This is executable bounded state-space exploration, not unbounded proof, crash/concurrency verification, SMT proof or production approval.

Source snapshot: ah-ledger.rs commit 7460f9d85ef4492f2173cd86e194f3c10a57df93, blob f90e7e4f6a9f0939eff33e1c28840826abf67477. Next: model per-asset balancing, overflow, concurrent admission and durable recovery; introduce solver-backed proofs with independently documented assumptions.
