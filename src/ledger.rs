#![forbid(unsafe_code)]
use std::collections::BTreeMap;

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct IdentifiedPosting<A, C> {
    pub account: A,
    pub asset: C,
    pub minor: i128,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Error {
    Invalid,
    Unbalanced,
    Overflow,
    IdConflict,
}

pub type Posting = IdentifiedPosting<u64, u32>;

pub struct IdentifiedLedger<A, C, I> {
    balances: BTreeMap<(A, C), i128>,
    journal: BTreeMap<I, Vec<IdentifiedPosting<A, C>>>,
}

pub type Ledger = IdentifiedLedger<u64, u32, u64>;

impl<A, C, I> Default for IdentifiedLedger<A, C, I> {
    fn default() -> Self {
        Self {
            balances: BTreeMap::new(),
            journal: BTreeMap::new(),
        }
    }
}

impl<A: Copy + Ord, C: Copy + Ord, I: Copy + Ord> IdentifiedLedger<A, C, I> {
    pub fn balance(&self, account: A, asset: C) -> i128 {
        self.balances.get(&(account, asset)).copied().unwrap_or(0)
    }

    pub fn post(&mut self, id: I, entries: &[IdentifiedPosting<A, C>]) -> Result<(), Error> {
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
        let mut totals = BTreeMap::<C, i128>::new();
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

/// An in-memory book partitioned by entity. Each operation is balanced and
/// idempotent within exactly one entity; this is not an authorization boundary.
pub struct EntityLedger<E, A, C, I> {
    books: BTreeMap<E, IdentifiedLedger<A, C, I>>,
}

impl<E, A, C, I> Default for EntityLedger<E, A, C, I> {
    fn default() -> Self {
        Self {
            books: BTreeMap::new(),
        }
    }
}

impl<E: Copy + Ord, A: Copy + Ord, C: Copy + Ord, I: Copy + Ord> EntityLedger<E, A, C, I> {
    pub fn balance(&self, entity: E, account: A, asset: C) -> i128 {
        self.books
            .get(&entity)
            .map_or(0, |book| book.balance(account, asset))
    }

    pub fn post(
        &mut self,
        entity: E,
        operation: I,
        entries: &[IdentifiedPosting<A, C>],
    ) -> Result<(), Error> {
        if let Some(book) = self.books.get_mut(&entity) {
            return book.post(operation, entries);
        }
        let mut book = IdentifiedLedger::default();
        book.post(operation, entries)?;
        self.books.insert(entity, book);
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
