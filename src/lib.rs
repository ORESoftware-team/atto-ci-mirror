#![forbid(unsafe_code)]
pub mod ledger;

#[cfg(test)]
mod model {
    use super::ledger::{Error, Ledger, Posting};

    #[derive(Clone, Copy, Debug)]
    struct Event {
        id: u64,
        amount: i128,
    }

    fn check(history: &[Event]) {
        let mut actual = Ledger::default();
        let mut expected = [None; 3];
        let mut balance = 0;
        for event in history {
            let mut result = Ok(());
            let slot = &mut expected[event.id as usize];
            match *slot {
                Some(amount) if amount != event.amount => result = Err(Error::IdConflict),
                Some(_) => {}
                None if event.amount == 0 => result = Err(Error::Invalid),
                None => {
                    *slot = Some(event.amount);
                    balance += event.amount;
                }
            }
            let postings = [
                Posting {
                    account: 1,
                    asset: 1,
                    minor: event.amount,
                },
                Posting {
                    account: 2,
                    asset: 1,
                    minor: -event.amount,
                },
            ];
            assert_eq!(actual.post(event.id, &postings), result, "{history:?}");
            assert_eq!(actual.balance(1, 1), balance, "{history:?}");
            assert_eq!(actual.balance(2, 1), -balance, "{history:?}");
        }
    }

    fn enumerate(history: &mut Vec<Event>, remaining: usize, count: &mut u64) {
        if remaining == 0 {
            check(history);
            *count += 1;
            return;
        }
        for id in 0..3 {
            for amount in -2..=2 {
                history.push(Event { id, amount });
                enumerate(history, remaining - 1, count);
                history.pop();
            }
        }
    }

    #[test]
    fn exhaustive_four_event_histories_refine_reference_model() {
        let mut count = 0;
        enumerate(&mut Vec::new(), 4, &mut count);
        assert_eq!(count, 50_625);
    }
}
