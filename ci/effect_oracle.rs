// Actual pinned Rust payment model. Each vector starts with fresh state.
#[allow(dead_code)]
#[path = "payment_snapshot.rs"]
mod payment;
use payment::{Command, Decision, Error, Key, Outcome, Payment};

fn encode(result: Result<Outcome, Error>) -> i64 {
    match result {
        Ok(Outcome::Admitted) => 1,
        Ok(Outcome::Pending) => 2,
        Ok(Outcome::Uncertain) => 3,
        Ok(Outcome::Confirmed) => 4,
        Ok(Outcome::Failed) => 5,
        Err(Error::ForeignScope) => -1,
        Err(Error::StaleWriter) => -2,
        Err(Error::InvalidIdentity) => -3,
        Err(Error::Conflict) => -4,
        Err(Error::Busy) => -5,
        Err(Error::StaleRevision) => -6,
        Err(Error::UnknownEffect) => -7,
        other => panic!("unexpected outcome: {other:?}"),
    }
}

fn main() {
    let mut count = 0;
    for phase in 0..=4 {
        for action in 1..=4 {
            for identity in 0..=2 {
                for content in 0..=1 {
                    for context in 0..=3 {
                        let mut p = Payment::new(Key { entity: 1, payment: 2, asset: 3 }).unwrap();
                        let auth = Command::Authorize(10);
                        assert_eq!(p.begin(p.context(), 1, auth), Ok(Outcome::Admitted));
                        assert_eq!(p.resolve(p.context(), 1, auth, Decision::Confirmed), Ok(Outcome::Confirmed));
                        let tracked = Command::Capture(2);
                        if phase != 0 {
                            assert_eq!(p.begin(p.context(), 2, tracked), Ok(Outcome::Admitted));
                        }
                        if phase == 2 {
                            p.reactivate().unwrap();
                        } else if phase >= 3 {
                            let decision = if phase == 3 { Decision::Confirmed } else { Decision::DefinitivelyFailed };
                            assert!(p.resolve(p.context(), 2, tracked, decision).is_ok());
                        }
                        // Move to a nonzero current epoch so a stale epoch can be constructed.
                        // Reactivating an ordinary pending effect would change its phase;
                        // use the next epoch as the mismatched writer in all cases.
                        let mut ctx = p.context();
                        match context {
                            1 => ctx.key.entity = 99,
                            2 => ctx.epoch += 1,
                            3 => ctx.revision -= 1,
                            _ => (),
                        }
                        let id = match identity { 0 => 0, 1 => 2, _ => 3 };
                        let command = Command::Capture(if content == 1 { 2 } else { 3 });
                        let before = (p.context(), p.amounts());
                        let outcome = match action {
                            1 => p.begin(ctx, id, command),
                            2 => p.mark_uncertain(ctx, id),
                            3 => p.resolve(ctx, id, command, Decision::Confirmed),
                            4 => p.resolve(ctx, id, command, Decision::DefinitivelyFailed),
                            _ => unreachable!(),
                        };
                        if outcome.is_err() {
                            assert_eq!((p.context(), p.amounts()), before);
                        }
                        println!("{phase} {action} {identity} {content} {context} {}", encode(outcome));
                        count += 1;
                    }
                }
            }
        }
    }
    assert_eq!(count, 480);
}
