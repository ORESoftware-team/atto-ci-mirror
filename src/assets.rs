//! Immutable asset metadata keyed by caller-supplied canonical identity.
//! Display symbols are not asset identifiers.
#![forbid(unsafe_code)]

use std::collections::BTreeMap;
use std::collections::btree_map::Entry;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Error {
    InvalidScale,
    InvalidSymbol,
    MetadataConflict,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Metadata {
    symbol: String,
    decimals: u8,
}

impl Metadata {
    /// The scale is limited to powers of ten representable by signed i128.
    /// Symbols are short display labels, not unique or canonical identifiers.
    pub fn new(symbol: &str, decimals: u8) -> Result<Self, Error> {
        if decimals > 38 {
            return Err(Error::InvalidScale);
        }
        if symbol.is_empty()
            || symbol.len() > 32
            || !symbol
                .bytes()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, b'.' | b'-' | b'_'))
        {
            return Err(Error::InvalidSymbol);
        }
        Ok(Self {
            symbol: symbol.into(),
            decimals,
        })
    }

    pub fn symbol(&self) -> &str {
        &self.symbol
    }

    pub const fn decimals(&self) -> u8 {
        self.decimals
    }
}

/// Canonical IDs are supplied by the identity-owning domain; this registry
/// does not substitute a ticker, network name, or local numeric alias.
pub struct Registry<A> {
    entries: BTreeMap<A, Metadata>,
}

impl<A> Default for Registry<A> {
    fn default() -> Self {
        Self {
            entries: BTreeMap::new(),
        }
    }
}

impl<A: Ord> Registry<A> {
    pub fn get(&self, id: &A) -> Option<&Metadata> {
        self.entries.get(id)
    }

    /// Identical registrations are idempotent. Changes require a separate,
    /// explicitly versioned migration; the previous definition is preserved.
    pub fn register(&mut self, id: A, metadata: Metadata) -> Result<(), Error> {
        match self.entries.entry(id) {
            Entry::Vacant(entry) => {
                entry.insert(metadata);
                Ok(())
            }
            Entry::Occupied(entry) if entry.get() == &metadata => Ok(()),
            Entry::Occupied(_) => Err(Error::MetadataConflict),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scale_is_bounded_for_exact_signed_minor_units() {
        for scale in 0..=u8::MAX {
            assert_eq!(Metadata::new("TEST", scale).is_ok(), scale <= 38);
        }
    }

    #[test]
    fn symbol_validation_rejects_empty_control_and_oversized_labels() {
        for symbol in ["", "USD\n", "USD EUR", "💰", "A/B"] {
            assert_eq!(Metadata::new(symbol, 2), Err(Error::InvalidSymbol));
        }
        assert_eq!(Metadata::new(&"X".repeat(33), 2), Err(Error::InvalidSymbol));
        assert!(Metadata::new("TEST-1", 2).is_ok());
    }

    #[test]
    fn duplicate_is_idempotent_and_conflict_does_not_mutate() {
        let mut registry = Registry::default();
        let original = Metadata::new("COIN", 8).unwrap();
        assert_eq!(registry.register(1, original.clone()), Ok(()));
        assert_eq!(registry.register(1, original.clone()), Ok(()));
        assert_eq!(
            registry.register(1, Metadata::new("COIN", 18).unwrap()),
            Err(Error::MetadataConflict)
        );
        assert_eq!(registry.get(&1), Some(&original));
        assert_eq!(registry.get(&2), None);
    }

    #[test]
    fn identical_ticker_does_not_collapse_distinct_identities() {
        let mut registry = Registry::default();
        let test = Metadata::new("TOKEN", 6).unwrap();
        let live = Metadata::new("TOKEN", 18).unwrap();
        registry.register(("test", 1), test.clone()).unwrap();
        registry.register(("live", 1), live.clone()).unwrap();
        assert_eq!(registry.get(&("test", 1)), Some(&test));
        assert_eq!(registry.get(&("live", 1)), Some(&live));
    }
}
