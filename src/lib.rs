//! Concentration threshold. Simulation-only domain primitives.
#![forbid(unsafe_code)]

/// Compares a position against an integer basis-point concentration limit.
/// Overflow and invalid portfolio values fail closed.
pub fn within_limit(position: u128, total: u128, limit_bps: u16) -> bool {
    if total == 0 || position > total || limit_bps > 10_000 {
        return false;
    }
    match (
        position.checked_mul(10_000),
        total.checked_mul(u128::from(limit_bps)),
    ) {
        (Some(left), Some(right)) => left <= right,
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_invalid_and_excessive_concentration() {
        assert!(within_limit(25, 100, 2500));
        assert!(!within_limit(26, 100, 2500));
        assert!(!within_limit(0, 0, 2500));
        assert!(!within_limit(101, 100, 10_000));
        assert!(!within_limit(1, 100, 10_001));
        assert!(!within_limit(u128::MAX, u128::MAX, 10_000));
    }
}
