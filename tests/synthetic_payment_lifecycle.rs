//! Synthetic reference model only; no external effects or trusted receipt provider.
use std::collections::BTreeMap;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Kind {
    Authorize,
    Capture,
    Release,
    Settle,
    Refund,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct Effect {
    entity: u64,
    payment: u64,
    asset: u32,
    id: u64,
    kind: Kind,
    amount: i64,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Command {
    Start(Kind, i64),
    Uncertain(Effect),
    Receipt(Effect, bool),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Outcome {
    Pending(Effect),
    Uncertain,
    Applied,
    Failed,
    DuplicateReceipt,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Reject {
    Scope,
    Epoch,
    Revision,
    Conflict,
    Pending,
    Invalid,
    Receipt,
    Overflow,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct Payment {
    entity: u64,
    payment: u64,
    asset: u32,
    epoch: u64,
    revision: u64,
    authorized: i64,
    captured: i64,
    released: i64,
    settled: i64,
    refunded: i64,
    pending: Option<(Effect, bool)>,
    history: BTreeMap<u64, (u64, Command, Outcome)>,
    receipts: BTreeMap<u64, (Effect, bool)>,
}

impl Payment {
    fn new() -> Self {
        Self {
            entity: 1,
            payment: 2,
            asset: 1,
            epoch: 1,
            revision: 0,
            authorized: 0,
            captured: 0,
            released: 0,
            settled: 0,
            refunded: 0,
            pending: None,
            history: BTreeMap::new(),
            receipts: BTreeMap::new(),
        }
    }

    fn invariant(&self) {
        assert!(0 <= self.refunded && self.refunded <= self.settled);
        assert!(self.settled <= self.captured && self.captured <= self.authorized);
        assert!(0 <= self.released && self.released <= self.authorized - self.captured);
    }

    fn capacity(&self, kind: Kind) -> i64 {
        match kind {
            Kind::Authorize => {
                if self.authorized == 0 {
                    i64::MAX
                } else {
                    0
                }
            }
            Kind::Capture | Kind::Release => self.authorized - self.captured - self.released,
            Kind::Settle => self.captured - self.settled,
            Kind::Refund => self.settled - self.refunded,
        }
    }

    fn submit(
        &mut self,
        scope: (u64, u64, u32),
        epoch: u64,
        revision: u64,
        id: u64,
        command: Command,
    ) -> Result<Outcome, Reject> {
        if scope != (self.entity, self.payment, self.asset) {
            return Err(Reject::Scope);
        }
        if epoch != self.epoch {
            return Err(Reject::Epoch);
        }
        if let Some(&(old_revision, old_command, outcome)) = self.history.get(&id) {
            return if (revision, command) == (old_revision, old_command) {
                Ok(outcome)
            } else {
                Err(Reject::Conflict)
            };
        }
        if revision != self.revision {
            return Err(Reject::Revision);
        }
        if let Command::Receipt(effect, confirmed) = command {
            if let Some(&prior) = self.receipts.get(&effect.id) {
                return if prior == (effect, confirmed) {
                    Ok(Outcome::DuplicateReceipt)
                } else {
                    Err(Reject::Receipt)
                };
            }
        }
        let next = revision.checked_add(1).ok_or(Reject::Overflow)?;
        let mut staged = self.clone();
        let outcome = match command {
            Command::Start(kind, amount) => {
                if staged.pending.is_some() {
                    return Err(Reject::Pending);
                }
                if amount <= 0 || amount > staged.capacity(kind) {
                    return Err(Reject::Invalid);
                }
                let effect = Effect {
                    entity: scope.0,
                    payment: scope.1,
                    asset: scope.2,
                    id,
                    kind,
                    amount,
                };
                staged.pending = Some((effect, false));
                Outcome::Pending(effect)
            }
            Command::Uncertain(effect) => {
                if staged.pending.map(|p| p.0) != Some(effect) {
                    return Err(Reject::Receipt);
                }
                staged.pending = Some((effect, true));
                Outcome::Uncertain
            }
            Command::Receipt(effect, confirmed) => {
                if staged.pending.map(|p| p.0) != Some(effect) {
                    return Err(Reject::Receipt);
                }
                if confirmed {
                    let target = match effect.kind {
                        Kind::Authorize => &mut staged.authorized,
                        Kind::Capture => &mut staged.captured,
                        Kind::Release => &mut staged.released,
                        Kind::Settle => &mut staged.settled,
                        Kind::Refund => &mut staged.refunded,
                    };
                    *target = target.checked_add(effect.amount).ok_or(Reject::Overflow)?;
                }
                staged.pending = None;
                staged.receipts.insert(effect.id, (effect, confirmed));
                if confirmed {
                    Outcome::Applied
                } else {
                    Outcome::Failed
                }
            }
        };
        staged.revision = next;
        staged.history.insert(id, (revision, command, outcome));
        staged.invariant();
        *self = staged;
        Ok(outcome)
    }
}

fn send(p: &mut Payment, id: u64, command: Command) -> Result<Outcome, Reject> {
    p.submit((1, 2, 1), 1, p.revision, id, command)
}

fn start(p: &mut Payment, id: u64, kind: Kind, amount: i64) -> Effect {
    match send(p, id, Command::Start(kind, amount)).unwrap() {
        Outcome::Pending(effect) => effect,
        _ => panic!("expected pending intent"),
    }
}

fn apply(p: &mut Payment, id: u64, kind: Kind, amount: i64) {
    let effect = start(p, id, kind, amount);
    assert_eq!(
        send(p, id + 1, Command::Receipt(effect, true)),
        Ok(Outcome::Applied)
    );
}

fn rejected(p: &mut Payment, id: u64, command: Command, expected: Reject) {
    let before = p.clone();
    assert_eq!(send(p, id, command), Err(expected));
    assert_eq!(*p, before);
}

#[test]
fn p01_p02_capture_limits() {
    let mut p = Payment::new();
    apply(&mut p, 1, Kind::Authorize, 1000);
    apply(&mut p, 3, Kind::Capture, 600);
    rejected(
        &mut p,
        5,
        Command::Start(Kind::Capture, 401),
        Reject::Invalid,
    );
    apply(&mut p, 5, Kind::Capture, 400);
    assert_eq!(p.captured, 1000);
}

#[test]
fn p03_p04_identical_replay_and_conflict() {
    let mut p = Payment::new();
    apply(&mut p, 1, Kind::Authorize, 1000);
    let revision = p.revision;
    let e = start(&mut p, 3, Kind::Capture, 600);
    assert_eq!(
        send(&mut p, 4, Command::Receipt(e, true)),
        Ok(Outcome::Applied)
    );
    let before = p.clone();
    assert_eq!(
        p.submit(
            (1, 2, 1),
            1,
            revision,
            3,
            Command::Start(Kind::Capture, 600)
        ),
        Ok(Outcome::Pending(e))
    );
    assert_eq!(
        p.submit(
            (1, 2, 1),
            1,
            revision,
            3,
            Command::Start(Kind::Capture, 601)
        ),
        Err(Reject::Conflict)
    );
    assert_eq!(
        send(&mut p, 5, Command::Receipt(e, true)),
        Ok(Outcome::DuplicateReceipt)
    );
    assert_eq!(p, before);
}

#[test]
fn p05_refund_bound() {
    let mut p = Payment::new();
    apply(&mut p, 1, Kind::Authorize, 1000);
    apply(&mut p, 3, Kind::Capture, 600);
    apply(&mut p, 5, Kind::Settle, 500);
    rejected(
        &mut p,
        7,
        Command::Start(Kind::Refund, 501),
        Reject::Invalid,
    );
    apply(&mut p, 7, Kind::Refund, 500);
    assert_eq!(p.refunded, 500);
}

#[test]
fn p06_p07_uncertain_requires_matching_receipt() {
    let mut p = Payment::new();
    apply(&mut p, 1, Kind::Authorize, 1000);
    let e = start(&mut p, 3, Kind::Capture, 600);
    assert_eq!(
        send(&mut p, 4, Command::Uncertain(e)),
        Ok(Outcome::Uncertain)
    );
    assert_eq!(p.captured, 0);
    rejected(
        &mut p,
        5,
        Command::Start(Kind::Release, 400),
        Reject::Pending,
    );
    let wrong = Effect { amount: 601, ..e };
    rejected(&mut p, 5, Command::Receipt(wrong, true), Reject::Receipt);
    assert_eq!(
        send(&mut p, 5, Command::Receipt(e, true)),
        Ok(Outcome::Applied)
    );
    let before = p.clone();
    assert_eq!(
        send(&mut p, 6, Command::Receipt(e, true)),
        Ok(Outcome::DuplicateReceipt)
    );
    rejected(&mut p, 6, Command::Receipt(e, false), Reject::Receipt);
    assert_eq!(p, before);
    assert_eq!(p.captured, 600);
}

#[test]
fn p08_p09_release_reduces_capacity() {
    let mut p = Payment::new();
    apply(&mut p, 1, Kind::Authorize, 1000);
    apply(&mut p, 3, Kind::Capture, 600);
    apply(&mut p, 5, Kind::Release, 400);
    rejected(&mut p, 7, Command::Start(Kind::Capture, 1), Reject::Invalid);
    assert_eq!((p.captured, p.released), (600, 400));
}

#[test]
fn p10_scope_revision_epoch_reject_before_mutation() {
    let mut p = Payment::new();
    let before = p.clone();
    let cmd = Command::Start(Kind::Authorize, 10);
    assert_eq!(p.submit((2, 2, 1), 1, 0, 1, cmd), Err(Reject::Scope));
    assert_eq!(p.submit((1, 3, 1), 1, 0, 1, cmd), Err(Reject::Scope));
    assert_eq!(p.submit((1, 2, 2), 1, 0, 1, cmd), Err(Reject::Scope));
    assert_eq!(p.submit((1, 2, 1), 0, 0, 1, cmd), Err(Reject::Epoch));
    assert_eq!(p.submit((1, 2, 1), 1, 1, 1, cmd), Err(Reject::Revision));
    assert_eq!(p, before);
}

#[test]
fn failed_effect_can_be_reconciled_without_applying_money() {
    let mut p = Payment::new();
    let e = start(&mut p, 1, Kind::Authorize, 10);
    assert_eq!(
        send(&mut p, 2, Command::Uncertain(e)),
        Ok(Outcome::Uncertain)
    );
    assert_eq!(
        send(&mut p, 3, Command::Receipt(e, false)),
        Ok(Outcome::Failed)
    );
    assert_eq!(p.authorized, 0);
    apply(&mut p, 4, Kind::Authorize, 10);
    assert_eq!(p.authorized, 10);
}

#[test]
fn p12_limit_and_revision_overflow_are_atomic() {
    let mut p = Payment::new();
    rejected(
        &mut p,
        1,
        Command::Start(Kind::Authorize, i64::MIN),
        Reject::Invalid,
    );
    apply(&mut p, 1, Kind::Authorize, i64::MAX);
    apply(&mut p, 3, Kind::Capture, i64::MAX);
    rejected(&mut p, 5, Command::Start(Kind::Capture, 1), Reject::Invalid);
    p.revision = u64::MAX;
    rejected(&mut p, 5, Command::Start(Kind::Settle, 1), Reject::Overflow);
}
