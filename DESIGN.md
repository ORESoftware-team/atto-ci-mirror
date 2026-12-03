# Scope

One in-memory book per legal entity; numeric account/asset identifiers are provisional. Signed postings must net to zero per asset. Exact ordered replay is idempotent. No persistence, account registry, spend authorization, reconciliation, crash recovery, or real-money operation. Exclusive mutable access serializes calls within a process; no distributed concurrency guarantees. Clone-based staging is deliberately simple and not production-scale.
