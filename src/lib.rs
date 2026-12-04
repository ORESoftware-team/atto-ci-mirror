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
    reversals: BTreeMap<I, I>,
}

pub type Ledger = IdentifiedLedger<u64, u32, u64>;

impl<A, C, I> Default for IdentifiedLedger<A, C, I> {
    fn default() -> Self {
        Self {
            balances: BTreeMap::new(),
            journal: BTreeMap::new(),
            reversals: BTreeMap::new(),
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


#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ReversalError {
    UnknownOriginal,
    AlreadyReversed,
    ReversalOfReversal,
    IdConflict,
    Posting(Error),
}

impl<A: Copy + Ord, C: Copy + Ord, I: Copy + Ord> IdentifiedLedger<A, C, I> {
    /// Append one linked compensation for an existing original.
    /// Exact retries are idempotent; a different reversal ID is rejected.
    /// This is an in-memory primitive, not authorization or durable storage.
    pub fn reverse(&mut self, original: I, reversal: I) -> Result<(), ReversalError> {
        if let Some(&existing) = self.reversals.get(&original) {
            return if existing == reversal {
                Ok(())
            } else {
                Err(ReversalError::AlreadyReversed)
            };
        }
        if self.reversals.values().any(|&id| id == original) {
            return Err(ReversalError::ReversalOfReversal);
        }
        if original == reversal || self.journal.contains_key(&reversal) {
            return Err(ReversalError::IdConflict);
        }
        let entries = self
            .journal
            .get(&original)
            .ok_or(ReversalError::UnknownOriginal)?;
        let compensation = entries
            .iter()
            .rev()
            .map(|p| {
                Ok(IdentifiedPosting {
                    account: p.account,
                    asset: p.asset,
                    minor: p
                        .minor
                        .checked_neg()
                        .ok_or(ReversalError::Posting(Error::Overflow))?,
                })
            })
            .collect::<Result<Vec<_>, ReversalError>>()?;
        self.post(reversal, &compensation)
            .map_err(ReversalError::Posting)?;
        self.reversals.insert(original, reversal);
        Ok(())
    }
}

impl<E: Copy + Ord, A: Copy + Ord, C: Copy + Ord, I: Copy + Ord> EntityLedger<E, A, C, I> {
    /// Only the selected entity's journal can be compensated.
    pub fn reverse(&mut self, entity: E, original: I, reversal: I) -> Result<(), ReversalError> {
        self.books
            .get_mut(&entity)
            .ok_or(ReversalError::UnknownOriginal)?
            .reverse(original, reversal)
    }
}

#[cfg(test)]
mod reversal_tests {
    use super::*;

    fn p(account: u64, minor: i128) -> Posting {
        Posting {
            account,
            asset: 1,
            minor,
        }
    }

    #[test]
    fn one_compensation_and_exact_retry_per_original() {
        let mut l = Ledger::default();
        l.post(1, &[p(1, 50), p(2, -50)]).unwrap();
        assert_eq!(l.reverse(1, 2), Ok(()));
        assert_eq!(l.reverse(1, 2), Ok(()));
        assert_eq!(l.reverse(1, 3), Err(ReversalError::AlreadyReversed));
        assert_eq!(l.reverse(2, 3), Err(ReversalError::ReversalOfReversal));
        assert_eq!(l.balance(1, 1), 0);
        assert_eq!(l.balance(2, 1), 0);
        assert_eq!(l.journal.len(), 2);
        assert_eq!(l.post(1, &[p(1, 50), p(2, -50)]), Ok(()));
        assert_eq!(l.balance(1, 1), 0);
    }

    #[test]
    fn preexisting_id_and_unrepresentable_compensation_do_not_mutate() {
        let mut l = Ledger::default();
        l.post(1, &[p(1, i128::MIN), p(2, i128::MAX), p(3, 1)])
            .unwrap();
        l.post(2, &[p(4, 1), p(5, -1)]).unwrap();
        let balances = l.balances.clone();
        let journal = l.journal.clone();
        assert_eq!(l.reverse(1, 2), Err(ReversalError::IdConflict));
        assert_eq!(
            l.reverse(1, 3),
            Err(ReversalError::Posting(Error::Overflow))
        );
        assert_eq!(l.balances, balances);
        assert_eq!(l.journal, journal);
        assert!(l.reversals.is_empty());
    }

    #[test]
    fn entity_scope_is_preserved() {
        let mut l = EntityLedger::<u64, u64, u32, u64>::default();
        l.post(1, 1, &[p(1, 50), p(2, -50)]).unwrap();
        l.post(2, 1, &[p(1, 70), p(2, -70)]).unwrap();
        assert_eq!(l.reverse(3, 1, 2), Err(ReversalError::UnknownOriginal));
        l.reverse(1, 1, 2).unwrap();
        assert_eq!(l.balance(1, 1, 1), 0);
        assert_eq!(l.balance(2, 1, 1), 70);
        assert_eq!(l.balance(2, 2, 1), -70);
    }

    #[test]
    fn exhaustive_small_post_and_reverse_conserve() {
        for value in -32_i128..=32 {
            if value == 0 {
                continue;
            }
            let mut l = Ledger::default();
            l.post(1, &[p(1, value), p(2, -value)]).unwrap();
            l.reverse(1, 2).unwrap();
            for retry in 0..4 {
                assert_eq!(l.reverse(1, 2), Ok(()));
                assert_eq!(
                    l.reverse(1, 3 + retry),
                    Err(ReversalError::AlreadyReversed)
                );
                assert_eq!(l.balance(1, 1), 0);
                assert_eq!(l.balance(2, 1), 0);
                assert_eq!(l.journal.len(), 2);
            }
        }
    }
}
