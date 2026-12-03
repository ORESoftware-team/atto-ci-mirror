#![forbid(unsafe_code)]
use std::collections::BTreeMap;

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Posting {
    pub account: u64,
    pub asset: u32,
    pub minor: i128,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Error {
    Invalid,
    Unbalanced,
    Overflow,
    IdConflict,
}

#[derive(Default)]
pub struct Ledger {
    balances: BTreeMap<(u64, u32), i128>,
    journal: BTreeMap<u64, Vec<Posting>>,
}

impl Ledger {
    pub fn balance(&self, account: u64, asset: u32) -> i128 {
        self.balances.get(&(account, asset)).copied().unwrap_or(0)
    }

    pub fn post(&mut self, id: u64, entries: &[Posting]) -> Result<(), Error> {
        if let Some(existing) = self.journal.get(&id) {
            return if existing == entries {
                Ok(())
            } else {
                Err(Error::IdConflict)
            };
        }
        if entries.len() < 2 || entries.iter().any(|p| p.minor == 0) {
            return Err(Error::Invalid);
        }
        let mut totals = BTreeMap::<u32, i128>::new();
        let mut staged = self.balances.clone();
        for p in entries {
            let total = totals.entry(p.asset).or_default();
            *total = total.checked_add(p.minor).ok_or(Error::Overflow)?;
            let balance = staged.entry((p.account, p.asset)).or_default();
            *balance = balance.checked_add(p.minor).ok_or(Error::Overflow)?;
        }
        if totals.values().any(|&v| v != 0) {
            return Err(Error::Unbalanced);
        }
        self.balances = staged;
        self.journal.insert(id, entries.to_vec());
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn posting(account: u64, asset: u32, minor: i128) -> Posting {
        Posting {
            account,
            asset,
            minor,
        }
    }

    #[test]
    fn retry_is_idempotent_and_conflict_is_rejected() {
        let mut l = Ledger::default();
        let p = [posting(1, 1, 50), posting(2, 1, -50)];
        assert_eq!(l.post(1, &p), Ok(()));
        assert_eq!(l.post(1, &p), Ok(()));
        assert_eq!(l.balance(1, 1), 50);
        assert_eq!(l.post(1, &p[..1]), Err(Error::IdConflict));
    }

    #[test]
    fn rejects_cross_asset_and_overflow_without_mutation() {
        let mut l = Ledger::default();
        assert_eq!(
            l.post(1, &[posting(1, 1, 5), posting(2, 2, -5)]),
            Err(Error::Unbalanced)
        );
        assert_eq!(l.balance(1, 1), 0);
        l.post(1, &[posting(1, 1, i128::MAX), posting(2, 1, -i128::MAX)])
            .unwrap();
        assert_eq!(
            l.post(2, &[posting(1, 1, 1), posting(2, 1, -1)]),
            Err(Error::Overflow)
        );
        assert_eq!(l.balance(1, 1), i128::MAX);
        assert_eq!(l.balance(2, 1), -i128::MAX);
    }
}
