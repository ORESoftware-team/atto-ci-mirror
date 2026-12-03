//! Confirmation observation. Simulation-only domain primitives.
#![forbid(unsafe_code)]

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Observation {
    Unseen,
    Included { height: u64 },
    Reorged,
}

/// Counts confirmations only for an included observation at a valid tip.
/// This is not an assertion of settlement finality.
pub fn confirmations(observation: Observation, tip: u64) -> Option<u64> {
    match observation {
        Observation::Included { height } => tip.checked_sub(height)?.checked_add(1),
        Observation::Unseen | Observation::Reorged => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reorg_and_impossible_heights_are_not_confirmed() {
        assert_eq!(confirmations(Observation::Reorged, 10), None);
        assert_eq!(confirmations(Observation::Unseen, 10), None);
        assert_eq!(
            confirmations(Observation::Included { height: 11 }, 10),
            None
        );
        assert_eq!(
            confirmations(Observation::Included { height: 10 }, 10),
            Some(1)
        );
    }
}
