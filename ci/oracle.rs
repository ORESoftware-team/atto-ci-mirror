// CI-only oracle built from an exact same-organization payment source snapshot.
#[allow(dead_code)]
#[path = "payment_snapshot.rs"]
mod payment;

use payment::{Command, Decision, Key, Outcome, Payment};

fn confirm(p: &mut Payment, id: u128, cmd: Command) {
    assert_eq!(p.begin(p.context(), id, cmd), Ok(Outcome::Admitted));
    assert_eq!(
        p.resolve(p.context(), id, cmd, Decision::Confirmed),
        Ok(Outcome::Confirmed)
    );
}

fn main() {
    let histories: &[&[Command]] = &[
        &[],
        &[Command::Authorize(10)],
        &[Command::Authorize(10), Command::Capture(6)],
        &[Command::Authorize(10), Command::Capture(6), Command::Release(4)],
        &[Command::Authorize(10), Command::Capture(6), Command::Settle(5)],
        &[Command::Authorize(10), Command::Capture(6), Command::Settle(5), Command::Refund(3)],
    ];
    let mut count = 0;
    for history in histories {
        for kind in 1..=5 {
            for amount in [-1, 0, 1, 2, 4, 5, 6, 10, 11] {
                let mut p = Payment::new(Key {entity: 1, payment: 2, asset: 3}).unwrap();
                for (index, cmd) in history.iter().enumerate() {
                    confirm(&mut p, index as u128 + 1, *cmd);
                }
                let before = p.amounts();
                let command = match kind {
                    1 => Command::Authorize(amount),
                    2 => Command::Capture(amount),
                    3 => Command::Release(amount),
                    4 => Command::Settle(amount),
                    5 => Command::Refund(amount),
                    _ => unreachable!(),
                };
                let context = p.context();
                let expected = match p.begin(context, 99, command) {
                    Ok(Outcome::Admitted) => {
                        assert_eq!(p.amounts(), before);
                        assert_eq!(p.resolve(p.context(), 99, command, Decision::Confirmed), Ok(Outcome::Confirmed));
                        let after = p.amounts();
                        match kind {
                            1 => after.authorized, 2 => after.captured, 3 => after.released,
                            4 => after.settled, 5 => after.refunded, _ => unreachable!(),
                        }
                    }
                    Err(_) => {
                        assert_eq!(p.amounts(), before);
                        assert_eq!(p.context(), context);
                        -1
                    }
                    other => panic!("unexpected initial outcome: {other:?}"),
                };
                println!("{} {} {} {} {} {} {} {}", kind, before.authorized, before.captured, before.released, before.settled, before.refunded, amount, expected);
                count += 1;
            }
        }
    }
    assert_eq!(count, 270);
}
