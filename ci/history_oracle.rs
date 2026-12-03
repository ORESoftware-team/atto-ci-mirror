// CI-only oracle: execute the existing pinned Rust payment implementation.
#[allow(dead_code)]
#[path = "payment_snapshot.rs"]
mod payment;

use payment::{Command, Decision, Key, Outcome, Payment};

fn command(kind: i128, amount: i128) -> Command {
    match kind {
        1 => Command::Authorize(amount),
        2 => Command::Capture(amount),
        3 => Command::Release(amount),
        4 => Command::Settle(amount),
        5 => Command::Refund(amount),
        _ => unreachable!(),
    }
}

fn main() {
    let seeds: &[&[(i128, i128)]] = &[
        &[],
        &[(1, 10)],
        &[(1, 10), (2, 6)],
        &[(1, 10), (2, 6), (3, 4)],
        &[(1, 10), (2, 6), (4, 5)],
        &[(1, 10), (2, 6), (4, 5), (5, 3)],
    ];
    let commands = [(1, 4), (2, 1), (2, 6), (3, 1), (4, 1), (5, 1), (2, 0), (5, 11)];
    let mut count = 0;
    for seed in seeds {
        for first in commands {
            for second in commands {
                let history: Vec<_> = seed.iter().copied().chain([first, second]).collect();
                let mut p = Payment::new(Key { entity: 1, payment: 2, asset: 3 }).unwrap();
                let mut witness = 0_i128;
                for (index, &(kind, amount)) in history.iter().enumerate() {
                    let id = index as u128 + 1;
                    let cmd = command(kind, amount);
                    let before = p.amounts();
                    let ctx = p.context();
                    let decision = match p.begin(ctx, id, cmd) {
                        Ok(Outcome::Admitted) => {
                            assert_eq!(p.amounts(), before);
                            assert_eq!(p.resolve(p.context(), id, cmd, Decision::Confirmed), Ok(Outcome::Confirmed));
                            let a = p.amounts();
                            match kind {
                                1 => a.authorized, 2 => a.captured, 3 => a.released,
                                4 => a.settled, 5 => a.refunded, _ => unreachable!(),
                            }
                        }
                        Err(_) => {
                            assert_eq!(p.amounts(), before);
                            assert_eq!(p.context(), ctx);
                            -1
                        }
                        other => panic!("unexpected admission: {other:?}"),
                    };
                    assert!((-1..=30).contains(&decision));
                    witness = witness * 32 + decision + 1;
                }
                let a = p.amounts();
                for value in [a.authorized, a.captured, a.released, a.settled, a.refunded] {
                    assert!((0..32).contains(&value));
                    witness = witness * 32 + value;
                }
                assert!(i64::try_from(witness).is_ok());
                print!("{witness}");
                for (kind, amount) in history { print!(" {kind} {amount}"); }
                println!();
                count += 1;
            }
        }
    }
    assert_eq!(count, 384);
}
