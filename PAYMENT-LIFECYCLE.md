# Payment lifecycle contract v0 (simulation)

This is an implementation-independent design contract, not executable Atto code or a payment network specification. Rust ledger and reservation services remain authoritative. No real assets or external payment rails.

## State and identity

A payment belongs to one legal entity and uses one currency and a stable payment ID. The authoritative operation key binds the entity, payment, command ID and canonical command content. A replay with identical content returns its recorded outcome; conflicting content is rejected. State includes version, authorized amount, captured amount, released authorization, settled amount, refunded amount and pending effect identity. All quantities are nonnegative checked minor units. A rejected command does not mutate state or emit effects.

## Commands

- Authorize(amount): from Created only, positive amount, after an affirmative reservation receipt. No authorization is inferred from a timeout.
- Capture(amount): positive; cannot exceed remaining authorization. Persist effect intent and await a matching authoritative receipt before confirming capture.
- Release(amount): positive; cannot exceed uncaptured, unreleased authorization. Expiration releases only the uncaptured remainder after reconciliation of pending captures.
- Settle(amount): positive; cannot exceed captured minus settled; requires matching authoritative settlement evidence.
- Refund(amount): positive; cannot exceed settled minus refunded; requires authoritative refund receipt. This conservative initial policy excludes pre-settlement refunds.
- MarkUncertain(effect): preserve intent and block conflicting operations; reconcile matching evidence before accepting a new conflicting effect. Timeout is not proof of failure.
- Reconcile(effect, outcome): authenticated matching evidence only; confirmed effects apply exactly once, definitively failed effects release the pending intent without applying money changes. No automatic resubmission while uncertain.

Initial implementation permits at most one unresolved effect per payment. Full payment-network support (fees, chargebacks, multiple settlements, incremental authorization and FX) is explicitly out of scope.

## Invariants

0 <= refunded <= settled <= captured <= authorized
0 <= released <= authorized - captured
No arithmetic wraps; rejected or duplicate commands cannot create a second financial effect. Persist state revision, inbox receipt and effect intent atomically in the future Rust storage transaction. Fence writers during reactivation. A supervisor never blindly retries unknown effects.

## Acceptance scenarios

| ID | Scenario | Expected |
|---|---|---|
| P01 | Authorize 1000; capture 600; capture 400 | captured 1000 |
| P02 | Authorize 1000; capture 600; request capture 401 | reject; captured remains 600 |
| P03 | Confirm capture 600 twice with identical operation identity | captured 600, one committed effect |
| P04 | Replay same operation identity with amount 601 | conflict; unchanged |
| P05 | Capture 600; settle 500; refund 501 | reject; refunded remains 0 |
| P06 | Capture effect times out | uncertain; no new conflicting effect |
| P07 | Recover and reconcile P06 with matching confirmed receipt | apply once; duplicate receipt is no-op |
| P08 | Authorize 1000; capture 600; release 400 | captured 600, released 400 |
| P09 | Try capture 1 after P08 | reject; unchanged |
| P10 | Foreign entity, stale revision, or stale writer epoch | reject before mutation |
| P11 | Crash after durable intent before acknowledgement | recover same operation identity; no duplicate effect |
| P12 | Arithmetic near representable limit | reject overflow; no mutation |

## Qualification

Implement a pure transition reference in Rust, then an Atto reducer and sealed-state actor with typed messages. Record compiler and backend identities and execute the same fixture cases in both languages. Extend to persisted timers, inbox/outbox and real crash-injection only after the pure contract passes. No skipped backend or hypothetical code counts as a passing test.
