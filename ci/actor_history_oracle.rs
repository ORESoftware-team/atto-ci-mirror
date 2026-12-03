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
        Err(Error::Conflict) => -4,
        Err(Error::UnknownEffect) => -7,
        other => panic!("unexpected {other:?}"),
    }
}
fn main() {
    for a in 1..=7 {
        for b in 1..=7 {
            for c in 1..=7 {
                let mut p = Payment::new(Key { entity: 1, payment: 1, asset: 3 }).unwrap();
                let auth = Command::Authorize(10);
                assert_eq!(p.begin(p.context(),1,auth),Ok(Outcome::Admitted));
                assert_eq!(p.resolve(p.context(),1,auth,Decision::Confirmed),Ok(Outcome::Confirmed));
                print!("{a} {b} {c}");
                for (seq, action) in [a,b,c].into_iter().enumerate() {
                    let cmd = Command::Capture(if [2,6,7].contains(&action) {3} else {2});
                    let ctx = p.context();
                    let before = p.amounts();
                    let result = match action {
                        1 | 2 => p.begin(ctx,2,cmd),
                        3 => p.mark_uncertain(ctx,2),
                        4 | 6 => p.resolve(ctx,2,cmd,Decision::Confirmed),
                        5 | 7 => p.resolve(ctx,2,cmd,Decision::DefinitivelyFailed),
                        _ => unreachable!(),
                    };
                    if result.is_err() {assert_eq!((p.context(),p.amounts()),(ctx,before));}
                    print!(" {} {} {} {seq}",encode(result),p.amounts().captured,p.context().revision);
                }
                println!();
            }
        }
    }
}
