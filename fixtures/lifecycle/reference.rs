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
    for targets in [[1, 2, 3], [1, 3, 2], [2, 1, 2], [3, 1, 2], [1, 1, 2], [4, -1, 3]] {
        let mut state = 0;
        let mut trace = 0;
        for target in targets {
            let next = decide(state, target);
            if next != -1 {
                state = next;
            }
            trace = trace * 10 + state;
        }
        println!("history {} {} {} {trace}", targets[0], targets[1], targets[2]);
    }
}
