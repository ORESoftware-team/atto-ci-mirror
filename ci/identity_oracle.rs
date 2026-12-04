// CI-only: actual existing same-organization Rust payment implementation.
#[allow(dead_code)]
#[path = "payment_snapshot.rs"]
mod payment;
use payment::{Command, Decision, Error, Key, Outcome, Payment};

use std::collections::BTreeSet;
// op, context mode, identity, kind, amount
type Action = (i128, i128, i128, i128, i128);

fn command(kind: i128, n: i128) -> Command {
    match kind {
        1 => Command::Authorize(n),
        2 => Command::Capture(n),
        3 => Command::Release(n),
        4 => Command::Settle(n),
        5 => Command::Refund(n),
        _ => unreachable!(),
    }
}
fn code(r: Result<Outcome, Error>) -> i128 {
    match r {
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
        Err(Error::InvalidState) => 14,
        Err(Error::InvalidIdentity) => 16,
        other => panic!("outside bounded profile: {other:?}"),
    }
}

fn run(ids: &[i128; 8], fail_last: bool) {
    let mut p = Payment::new(Key {entity: 1, payment: 2, asset: 3}).unwrap();
    let mut known = BTreeSet::new();
    let mut actions: Vec<Action> = Vec::new();
    let plan = [(1,10),(2,3),(4,2),(5,1),(3,2),(2,2),(4,2),(5,1)];
    for (i, (&id, &(kind, amount))) in ids.iter().zip(plan.iter()).enumerate() {
        actions.push((1,0,id,kind,0)); // rejection must not reserve identity
        actions.push((1,0,id,kind,amount));
        actions.push((1,0,id,kind,amount)); // pending retry
        if i < 7 { actions.push((1,0,ids[i+1],2,1)); } // competing intent
        actions.push((2,0,id,kind,0));
        actions.push((5,0,id,kind,0)); // simulated epoch advance
        let receipt = if fail_last && i == 7 {4} else {3};
        actions.push((receipt,0,id,kind,amount));
        actions.push((receipt,0,id,kind,amount)); // exact receipt replay
        actions.push((1,0,id,kind,amount+1)); // conflicting content
        actions.push((1,2,id,kind,amount)); // stale writer
    }
    actions.extend([(1,0,999,2,1),(3,0,999,2,1),(1,1,999,2,1),(1,0,0,2,1)]);
    // Exhaustive 4 x 4 x 3 context/operation/identity-class matrix at capacity.
    // The first admitted authorization remains a confirmed record.
    for mode in 0..4 {
        for op in 1..=4 {
            for id in [0, 1001, ids[0]] {
                actions.push((op,mode,id,1,10));
            }
        }
    }
    for (&id,&(kind,amount)) in ids.iter().zip(plan.iter()) {
        actions.push((1,0,id,kind,amount)); // replay after capacity exhausted
    }
    let mut counts=[0_usize;17];
    let mut output=Vec::new();
    for &(op,mode,id,k,n) in &actions {
        let before=p.amounts();
        let old=p.context();
        let mut ctx=old;
        if mode==1 {ctx.key.entity=2;}
        if mode==2 {ctx.epoch-=1;}
        if mode==3 {ctx.revision=if ctx.revision==0 {1}else{ctx.revision-1};}
        let result=if op==5 {
            p.reactivate().unwrap();13
        } else if op==1 && mode==0 && id>0 && known.len()==8 && !known.contains(&id) {
            // Explicit bounded adapter policy: never evict recorded identities.
            15
        } else {
            let cmd=command(k,n);
            let id_u=id as u128;
            let result=match op {
                1=>code(p.begin(ctx,id_u,cmd)),
                2=>code(p.mark_uncertain(ctx,id_u)),
                3=>code(p.resolve(ctx,id_u,cmd,Decision::Confirmed)),
                4=>code(p.resolve(ctx,id_u,cmd,Decision::DefinitivelyFailed)),
                _=>unreachable!(),
            };
            if result==1 {assert!(known.insert(id));assert!(known.len()<=8);}
            result
        };
        if (6..=12).contains(&result)||result>=14 {
            assert_eq!(p.amounts(),before);
            assert_eq!(p.context(),old);
        }
        counts[result as usize]+=1;
        let a=p.amounts();
        output.extend([result,a.authorized,a.captured,a.released,a.settled,a.refunded,i128::from(p.context().revision),i128::from(p.context().epoch)]);
    }
    assert_eq!(known.len(),8);
    assert_eq!(counts[1],8);
    assert_eq!(counts[15],2);
    assert_eq!(counts[16],9);
    assert_eq!(counts[10],7);
    assert_eq!(counts[9],10);
    assert_eq!(p.amounts().captured,5);
    assert_eq!(p.amounts().refunded,if fail_last {1}else{2});
    print!("{}",actions.len());
    for (op,m,id,k,n) in actions {print!(" {op} {m} {id} {k} {n}");}
    print!(" |");
    for value in output {print!(" {value}");}
    println!();
}
fn main() {
    let base=[101,201,301,401,501,601,701,801];
    for shift in 0..8 {
        for reverse in [false,true] {
            let mut ids=[0_i128;8];
            for (i,id) in ids.iter_mut().enumerate() {
                *id=base[(i+shift)%8];
            }
            if reverse {ids.reverse();}
            for fail in [false,true] {run(&ids,fail);}
        }
    }
}
