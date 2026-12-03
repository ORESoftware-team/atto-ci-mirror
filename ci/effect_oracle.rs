// Exact existing Rust snapshot is the independent reference for the guest.
#[allow(dead_code)]
#[path = "payment_snapshot.rs"]
mod payment;
use payment::{Command, Decision, Error, Key, Outcome, Payment};

fn outcome(result: Result<Outcome, Error>) -> i128 {
    match result {
        Ok(Outcome::Admitted) => 1,
        Ok(Outcome::Pending) => 2,
        Ok(Outcome::Uncertain) => 3,
        Ok(Outcome::Confirmed) => 4,
        Ok(Outcome::Failed) => 5,
        Err(Error::ForeignScope) => 6,
        Err(Error::StaleWriter) => 7,
        Err(Error::StaleRevision) => 8,
        Err(Error::Conflict) => 9,
        Err(Error::Busy) => 10,
        Err(Error::InvalidAmount) => 11,
        Err(Error::UnknownEffect) => 12,
        other => panic!("out of bounded profile: {other:?}"),
    }
}

fn main() {
    // op, context, slot, amount. Reactivation does not consume a command context.
    let actions: [(i128, i128, i128, i128); 14] = [
        (1, 0, 0, 3), (1, 0, 0, 4), (1, 0, 1, 3),
        (2, 0, 0, 0), (3, 0, 0, 3), (4, 0, 0, 3),
        (3, 0, 0, 4), (2, 0, 1, 0), (3, 0, 1, 3),
        (1, 1, 0, 3), (1, 2, 0, 3), (1, 3, 0, 3),
        (5, 0, 0, 0), (1, 0, 0, 11),
    ];
    let mut count = 0;
    for first in actions {
        for second in actions {
            for third in actions {
                let history = [first, second, third];
                let mut p = Payment::new(Key {entity: 1, payment: 2, asset: 3}).unwrap();
                assert_eq!(p.begin(p.context(), 1, Command::Authorize(10)), Ok(Outcome::Admitted));
                assert_eq!(p.resolve(p.context(), 1, Command::Authorize(10), Decision::Confirmed), Ok(Outcome::Confirmed));
                let mut witness = 0_i128;
                for (op, mode, slot, amount) in history {
                    let mut ctx = p.context();
                    let id = slot as u128 + 2;
                    match mode {
                        1 => ctx.key.entity = 2,
                        2 => ctx.epoch -= 1,
                        3 => ctx.revision -= 1,
                        _ => {}
                    }
                    let before = p.amounts();
                    let old = p.context();
                    let code = match op {
                        1 => outcome(p.begin(ctx, id, Command::Capture(amount))),
                        2 => outcome(p.mark_uncertain(ctx, id)),
                        3 => outcome(p.resolve(ctx, id, Command::Capture(amount), Decision::Confirmed)),
                        4 => outcome(p.resolve(ctx, id, Command::Capture(amount), Decision::DefinitivelyFailed)),
                        5 => { p.reactivate().unwrap(); 13 }
                        _ => unreachable!(),
                    };
                    if (6..=12).contains(&code) {
                        assert_eq!(before, p.amounts());
                        assert_eq!(old, p.context());
                    }
                    let after = p.amounts();
                    assert_eq!((after.authorized, after.released, after.settled, after.refunded), (10, 0, 0, 0));
                    for digit in [code, after.captured, i128::from(p.context().revision), i128::from(p.context().epoch)] {
                        assert!((0..16).contains(&digit));
                        witness = witness * 16 + digit;
                    }
                }
                print!("{witness}");
                for (op, mode, slot, amount) in history { print!(" {op} {mode} {slot} {amount}"); }
                println!();
                count += 1;
            }
        }
    }
    assert_eq!(count, 2744);
}
