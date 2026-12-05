# Durable financial transactions v1 (proposed, simulation only)

Ledger owns authoritative posting. Lending owns repayment allocation, settlement owns confirmation evidence, and inbox/outbox owns intent lifecycle. This contract does not grant payment or custody authority.

## Single database commit

An admitted operation is keyed by immutable (entity, operation kind, operation ID). Bind the complete canonical request, including account IDs, asset, amount, loan or settlement identity, and authenticated evidence identity where applicable. Authorization is evaluated before disclosing any replay receipt. An exact authorized retry returns the original receipt; a conflicting payload is rejected. Do not evict active or replayable identities.

For new repayment, lock/fence the loan version and affected ledger rows in a consistent order, validate positive amount and checked interest-first allocation, and stage balanced journal postings, new debt/version, immutable receipt and outgoing intent in one PostgreSQL transaction. No independently committed balance or loan update. A settled effect must bind the confirmed settlement sequence, payload and one stable effect ID. External delivery is outside this transaction and may be uncertain; never blindly resend.

Reject stale versions, conflicting identities, exhausted versions, unsupported assets and arithmetic errors without partial writes. Unique constraints are the final admission fence; retry whole transactions for serialization conflicts. A response is not proof of durability unless commit succeeds. An ambiguous commit response is resolved by querying the exact operation ID under the same authorization boundary.

## Acceptance tests (not yet executed)

- Kill connection before commit: none of debt, journal, receipt or intent exists.
- Commit and lose response: retry returns the same receipt and changes no balance or debt.
- Two simultaneous exact retries: one logical posting and one intent.
- Concurrent different repayments against same debt: no overpayment or lost update; journal balanced by asset.
- Same ID with different amount, loan, account, asset, or evidence: no mutation.
- Committed receipt and outbox survive a disposable database crash; unfinished transaction rolls back.
- Unconfirmed or conflicting effect: no dispatch admission. Uncertain external outcome: reconcile before retry.
- Non-owner role, actual separate login, cross-entity replay, revoked authorization, and role drop/recreate: no disclosure or unauthorized mutation.
- Independent reconciliation recomputes balances and remaining principal/interest from committed journal and receipts.

Use only synthetic accounts and funds. Record exact commit, database version, isolation, test command and results. No cross-database atomicity or external exactly-once delivery claim. Existing pool crash tests are a baseline, not qualification of this new protocol.
