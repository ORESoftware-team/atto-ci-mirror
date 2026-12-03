#[path = "transactions.rs"]
mod transactions;

use transactions::Status;

fn status(n: i64) -> Option<Status> {
    match n {
        0 => Some(Status::Pending),
        1 => Some(Status::Authorized),
        2 => Some(Status::Posted),
        3 => Some(Status::Rejected),
        _ => None,
    }
}

fn decide(from: i64, to: i64) -> i64 {
    match (status(from), status(to)) {
        (Some(a), Some(b)) if a.can_transition_to(b) => to,
        _ => -1,
    }
}

fn main() {
    for from in -1..=4 {
        for to in -1..=4 {
            println!("pair {from} {to} {}", decide(from, to));
        }
    }
    for a in -1..=4 {
        for b in -1..=4 {
            for c in -1..=4 {
                let mut state = 0;
                let mut trace = 0;
                for target in [a, b, c] {
                    let next = decide(state, target);
                    if next != -1 {
                        state = next;
                    }
                    trace = trace * 10 + state;
                }
                println!("history {a} {b} {c} {trace}");
            }
        }
    }
}
