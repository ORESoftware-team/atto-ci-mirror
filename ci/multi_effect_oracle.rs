// CI-only: actual existing same-organization Rust payment implementation.
#[allow(dead_code)]
#[path = "payment_snapshot.rs"]
mod payment;
use payment::{Command, Decision, Error, Key, Outcome, Payment};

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
        other => panic!("outside bounded profile: {other:?}"),
    }
}
fn run(kind: i128, seed: &[(i128, i128)], history: &[Action]) {
    let mut p = Payment::new(Key {entity: 1, payment: 2, asset: 3}).unwrap();
    for (i, &(k,n)) in seed.iter().enumerate() {
        let cmd = command(k,n);
        let id = 100 + i as u128;
        assert_eq!(p.begin(p.context(),id,cmd),Ok(Outcome::Admitted));
        assert_eq!(p.resolve(p.context(),id,cmd,Decision::Confirmed),Ok(Outcome::Confirmed));
    }
    let init = p.amounts();
    let revision = p.context().revision;
    let mut outcomes = 0_i128;
    let actor_turns = std::env::args().any(|arg| arg == "--actor-turns");
    let mut turns = Vec::new();
    for &(op, mode, slot, k, n) in history {
        let mut ctx=p.context();
        match mode {
            1=>ctx.key.entity=2,
            2=>ctx.epoch-=1,
            3=>ctx.revision=ctx.revision.saturating_sub(1),
            _=>{}
        }
        // At revision zero, stale-revision requests use a future revision.
        if mode==3 && p.context().revision==0 {ctx.revision=1;}
        let id=slot as u128+1;
        let before=p.amounts();
        let old=p.context();
        let cmd=command(k,n);
        let result=match op {
            1=>code(p.begin(ctx,id,cmd)),
            2=>code(p.mark_uncertain(ctx,id)),
            3=>code(p.resolve(ctx,id,cmd,Decision::Confirmed)),
            4=>code(p.resolve(ctx,id,cmd,Decision::DefinitivelyFailed)),
            5=>{p.reactivate().unwrap();13}
            _=>unreachable!(),
        };
        if (6..=12).contains(&result)||result==14 {
            assert_eq!(p.amounts(),before);
            assert_eq!(p.context(),old);
        }
        outcomes=outcomes*16+result;
        if actor_turns {
            let a=p.amounts();
            turns.extend([result,a.authorized,a.captured,a.released,a.settled,a.refunded,i128::from(p.context().revision),i128::from(p.context().epoch)]);
        }
    }
    let a=p.amounts();
    let mut witness=outcomes;
    for v in [a.authorized,a.captured,a.released,a.settled,a.refunded,i128::from(p.context().revision),i128::from(p.context().epoch)] {
        assert!((0..16).contains(&v));
        witness=witness*16+v;
    }
    assert!(i64::try_from(witness).is_ok());
    print!("{witness} {kind} {} {} {} {} {} {revision}",init.authorized,init.captured,init.released,init.settled,init.refunded);
    for &(op,m,slot,k,n) in history {print!(" {op} {m} {slot} {k} {n}");}
    if actor_turns {
        print!(" |");
        for value in turns { print!(" {value}"); }
    }
    println!();
}
fn main() {
    let seeds: &[&[(i128,i128)]] = &[
        &[], &[(1,10)], &[(1,10)], &[(1,10),(2,6)], &[(1,10),(2,6),(4,5)],
    ];
    let mut count=0;
    for (idx,seed) in seeds.iter().enumerate() {
        let k=idx as i128+1;
        let other=if k==5 {1}else{k+1};
        let actions: [Action;14]=[
            (1,0,0,k,3),(1,0,0,k,4),(1,0,1,other,3),
            (2,0,0,k,0),(3,0,0,k,3),(4,0,0,k,3),
            (3,0,0,other,3),(1,0,0,other,3),(3,0,1,other,3),
            (1,1,0,k,3),(1,2,0,k,3),(1,3,0,k,3),
            (5,0,0,k,0),(1,0,0,k,11),
        ];
        for a in actions {
            run(k,seed,&[a]);count+=1;
            for b in actions {
                run(k,seed,&[a,b]);count+=1;
                for c in actions {run(k,seed,&[a,b,c]);count+=1;}
            }
        }
        // Longer explicit uncertainty -> reactivation -> reconciliation -> replay paths.
        for receipt in [3,4] {
            run(k,seed,&[(1,0,0,k,3),(2,0,0,k,0),(5,0,0,k,0),(receipt,0,0,k,3),(receipt,0,0,k,3)]);
            count+=1;
        }
    }
    assert_eq!(count,14780);
}
