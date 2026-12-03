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
        other => panic!("unexpected result: {other:?}"),
    }
}

fn main() {
    let histories: &[&[i64]] = &[&[4,1,1,2,3,3,4,4,5,1], &[5,1,2,3,1,5,5,4,1]];
    for (index, history) in histories.iter().enumerate() {
        let mut p = Payment::new(Key { entity: 1, payment: index as u64 + 1, asset: 3 }).unwrap();
        let auth = Command::Authorize(10);
        assert_eq!(p.begin(p.context(),1,auth),Ok(Outcome::Admitted));
        assert_eq!(p.resolve(p.context(),1,auth,Decision::Confirmed),Ok(Outcome::Confirmed));
        for (seq, action) in history.iter().enumerate() {
            let cmd = Command::Capture(2);
            let ctx = p.context();
            let decision = match action {
                1 => p.begin(ctx,2,cmd),
                2 => p.begin(ctx,2,Command::Capture(3)),
                3 => p.mark_uncertain(ctx,2),
                4 => p.resolve(ctx,2,cmd,Decision::Confirmed),
                5 => p.resolve(ctx,2,cmd,Decision::DefinitivelyFailed),
                _ => unreachable!(),
            };
            println!("{index} {} {} {} {seq}",encode(decision),p.amounts().captured,p.context().revision);
        }
        assert_eq!(p.amounts().captured, if index == 0 {2} else {0});
        assert_eq!(p.context().revision,5);
    }
}
