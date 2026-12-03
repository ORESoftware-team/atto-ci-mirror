//! Logical interruptions only: the reference models remain in memory.
#[path = "snapshots/outbox/mod.rs"]
pub mod outbox;
#[path = "snapshots/payment.rs"]
pub mod payment;

pub use outbox::State;

use ah_fault_injection::Schedule;
use outbox::journal::{Command as JournalCommand, Error as JournalError, Journal};
use payment::{Command, Decision, Key, Outcome, Payment};
use std::num::NonZeroU64;

fn scenario(fail_at: u64) {
    let mut faults = Schedule::new(NonZeroU64::new(fail_at).unwrap());
    let mut payment = Payment::new(Key {
        entity: 1,
        payment: 2,
        asset: 3,
    })
    .unwrap();
    let mut journal = Journal::default();
    let authorize = Command::Authorize(100);
    assert_eq!(
        payment.begin(payment.context(), 1, authorize),
        Ok(Outcome::Admitted)
    );
    assert_eq!(
        payment.resolve(payment.context(), 1, authorize, Decision::Confirmed),
        Ok(Outcome::Confirmed)
    );

    let capture = Command::Capture(60);
    let intent = JournalCommand {
        operation: 2,
        expected_revision: 0,
        request: b"capture:60".to_vec(),
        next_state: b"capture-intent".to_vec(),
        effect: Some(b"provider-capture:60".to_vec()),
    };
    assert_eq!(
        payment.begin(payment.context(), 2, capture),
        Ok(Outcome::Admitted)
    );
    assert!(!journal.commit(intent.clone()).unwrap().replay);
    journal.transition(2, State::Dispatching).unwrap();

    // Synthetic provider oracle: only this branch executes the effect.
    // A negative receipt is assumed authoritative for this test, not inferred
    // from a real timeout.
    let after_dispatch = faults.advance().unwrap();
    let provider_effects = u8::from(!after_dispatch);
    let decision = if after_dispatch {
        Decision::DefinitivelyFailed
    } else {
        Decision::Confirmed
    };
    let after_provider = !after_dispatch && faults.advance().unwrap();

    if after_dispatch || after_provider {
        let stale = payment.context();
        let recovered = payment.reactivate().unwrap();
        assert_eq!(
            payment.resolve(stale, 2, capture, decision),
            Err(payment::Error::StaleWriter)
        );
        journal.transition(2, State::Uncertain).unwrap();
        assert_eq!(payment.begin(recovered, 2, capture), Ok(Outcome::Uncertain));
        assert!(journal.commit(intent.clone()).unwrap().replay);
        assert_eq!(
            journal.transition(2, State::Dispatching),
            Err(JournalError::InvalidTransition)
        );
    }

    let expected = match decision {
        Decision::Confirmed => Outcome::Confirmed,
        Decision::DefinitivelyFailed => Outcome::Failed,
    };
    assert_eq!(
        payment.resolve(payment.context(), 2, capture, decision),
        Ok(expected)
    );

    // Interruption after payment resolution but before outbox confirmation.
    if !after_dispatch && !after_provider && faults.advance().unwrap() {
        payment.reactivate().unwrap();
        journal.transition(2, State::Uncertain).unwrap();
        assert_eq!(
            payment.begin(payment.context(), 2, capture),
            Ok(Outcome::Confirmed)
        );
        assert!(journal.commit(intent.clone()).unwrap().replay);
        assert_eq!(
            journal.transition(2, State::Dispatching),
            Err(JournalError::InvalidTransition)
        );
    }

    let terminal = match decision {
        Decision::Confirmed => State::Confirmed,
        Decision::DefinitivelyFailed => State::Rejected,
    };
    journal.transition(2, terminal).unwrap();
    assert_eq!(
        payment.resolve(payment.context(), 2, capture, decision),
        Ok(expected)
    );
    assert!(journal.commit(intent).unwrap().replay);
    assert_eq!(journal.effect(2).unwrap().0, terminal);
    assert_eq!(
        journal.transition(2, State::Dispatching),
        Err(JournalError::InvalidTransition)
    );
    assert_eq!(
        payment.amounts().captured,
        i128::from(provider_effects) * 60
    );
    assert_eq!(payment.amounts().authorized, 100);
}

#[test]
fn every_dispatch_fault_boundary_and_normal_path() {
    // 1: after dispatch admission, 2: after provider effect,
    // 3: after payment resolution, 4: no injected interruption.
    for index in 1..=4 {
        scenario(index);
    }
}

#[test]
fn pre_dispatch_interruption_preserves_exact_intent_and_admits_once() {
    // Logical recovery under a single trusted owner. The journal is not
    // durable or writer-fenced; a real restart requires those guarantees.
    for committed_before_interruption in [false, true] {
        let mut payment = Payment::new(Key {
            entity: 1,
            payment: 2,
            asset: 3,
        })
        .unwrap();
        let mut journal = Journal::default();
        let authorize = Command::Authorize(100);
        payment.begin(payment.context(), 1, authorize).unwrap();
        payment
            .resolve(payment.context(), 1, authorize, Decision::Confirmed)
            .unwrap();

        let capture = Command::Capture(60);
        let intent = JournalCommand {
            operation: 2,
            expected_revision: 0,
            request: b"capture:60".to_vec(),
            next_state: b"capture-intent".to_vec(),
            effect: Some(b"provider-capture:60".to_vec()),
        };
        assert_eq!(
            payment.begin(payment.context(), 2, capture),
            Ok(Outcome::Admitted)
        );
        if committed_before_interruption {
            assert!(!journal.commit(intent.clone()).unwrap().replay);
        } else {
            assert_eq!(journal.effect(2), None);
            assert_eq!(
                journal.transition(2, State::Dispatching),
                Err(JournalError::Unknown)
            );
        }

        let stale = payment.context();
        let recovered = payment.reactivate().unwrap();
        assert_eq!(
            payment.begin(stale, 2, capture),
            Err(payment::Error::StaleWriter)
        );
        assert_eq!(payment.begin(recovered, 2, capture), Ok(Outcome::Uncertain));
        assert_eq!(
            payment.begin(recovered, 2, Command::Capture(61)),
            Err(payment::Error::Conflict)
        );
        assert_eq!(payment.amounts().captured, 0);

        // The test retains the exact original command; it does not infer
        // missing intent from payment state or claim it survives a crash.
        let receipt = journal.commit(intent.clone()).unwrap();
        assert_eq!(receipt.replay, committed_before_interruption);
        assert_eq!(receipt.revision, 1);
        assert_eq!(
            journal.effect(2),
            Some((State::Pending, &b"provider-capture:60"[..]))
        );
        let mut conflicting = intent.clone();
        conflicting.effect = Some(b"provider-capture:61".to_vec());
        assert_eq!(journal.commit(conflicting), Err(JournalError::Conflict));
        assert!(journal.commit(intent.clone()).unwrap().replay);

        // A replay receipt is not dispatch permission. Only a new Pending
        // -> Dispatching transition lets this single-owner oracle act.
        let mut provider_effects = 0;
        for _ in 0..2 {
            match journal.transition(2, State::Dispatching) {
                Ok(()) => provider_effects += 1,
                Err(error) => assert_eq!(error, JournalError::InvalidTransition),
            }
        }
        assert_eq!(provider_effects, 1);
        assert_eq!(
            payment.resolve(stale, 2, capture, Decision::Confirmed),
            Err(payment::Error::StaleWriter)
        );
        assert_eq!(
            payment.resolve(recovered, 2, capture, Decision::Confirmed),
            Ok(Outcome::Confirmed)
        );
        journal.transition(2, State::Confirmed).unwrap();
        assert_eq!(
            payment.resolve(recovered, 2, capture, Decision::Confirmed),
            Ok(Outcome::Confirmed)
        );
        assert!(journal.commit(intent).unwrap().replay);
        assert_eq!(
            journal.transition(2, State::Dispatching),
            Err(JournalError::InvalidTransition)
        );
        assert_eq!(payment.amounts().captured, 60);
        assert_eq!(payment.amounts().authorized, 100);
        assert_eq!(provider_effects, 1);
    }
}
