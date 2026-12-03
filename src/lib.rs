//! Checked exposure admission. Simulation-only domain primitives.
#![forbid(unsafe_code)]

/// Exposure admission within one explicitly chosen unit; not a credit decision.
pub fn within_limit(current: u128, proposed: u128, limit: u128) -> bool {
    current
        .checked_add(proposed)
        .is_some_and(|total| total <= limit)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exposure_boundaries_and_overflow() {
        assert!(within_limit(4, 6, 10));
        assert!(!within_limit(4, 7, 10));
        assert!(!within_limit(11, 0, 10));
        assert!(!within_limit(u128::MAX, 1, u128::MAX));
    }
}
