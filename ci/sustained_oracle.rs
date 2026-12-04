#[allow(dead_code)]
#[path = "payment_snapshot.rs"]
mod payment;
use payment::{Command, Decision, Key, Outcome, Payment};
use std::io::{self, Write};

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let actors: usize = args[1].parse().unwrap();
    let cycles: usize = args[2].parse().unwrap();
    assert!((1..=16).contains(&actors));
    assert!(cycles <= 1250);
    let mut out = io::BufWriter::new(io::stdout().lock());
    for actor in 0..actors {
        let mut p = Payment::new(Key { entity: 1, payment: actor as u64 + 1, asset: 3 }).unwrap();
        assert_eq!(p.begin(p.context(), 1, Command::Authorize(10)), Ok(Outcome::Admitted));
        assert_eq!(p.resolve(p.context(), 1, Command::Authorize(10), Decision::Confirmed), Ok(Outcome::Confirmed));
        for _ in 0..cycles {
            // 1,5,5,3,9,13,10,0: two captures, identical receipt replay,
            // reactivation, foreign-context rejection and invalid fixture code.
            for action in [1,5,5,3,9,13,10,0] {
                let old = p.context();
                let before = p.amounts();
                let result = match action {
                    1 => p.begin(old, 2, Command::Capture(3)),
                    5 => p.resolve(old, 2, Command::Capture(3), Decision::Confirmed),
                    3 => p.begin(old, 3, Command::Capture(3)),
                    9 => p.resolve(old, 3, Command::Capture(3), Decision::Confirmed),
                    13 => {
                        p.reactivate().unwrap();
                        writeln!(out, "13\n{}\n{}\n{}",p.amounts().captured,p.context().revision,p.context().epoch).unwrap();
                        continue;
                    }
                    10 => {
                        let mut foreign = old;
                        foreign.key.entity = 2;
                        p.begin(foreign, 2, Command::Capture(3))
                    }
                    0 => {
                        // Fixture vocabulary rejection occurs before the domain API.
                        writeln!(out,"-1").unwrap();
                        continue;
                    }
                    _ => unreachable!(),
                };
                let code = match result {
                    Ok(Outcome::Admitted) => 1,
                    Ok(Outcome::Confirmed) => 4,
                    Err(payment::Error::ForeignScope) => {
                        assert_eq!(p.context(),old);
                        assert_eq!(p.amounts(),before);
                        6
                    }
                    other => panic!("unexpected sustained oracle outcome: {other:?}"),
                };
                let after = p.amounts();
                assert!(after.captured <= 6);
                writeln!(out,"{code}\n{}\n{}\n{}",after.captured,p.context().revision,p.context().epoch).unwrap();
            }
            assert_eq!(p.amounts().captured,6);
        }
    }
}
