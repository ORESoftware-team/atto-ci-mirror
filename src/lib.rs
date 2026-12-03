//! Solana blockhash expiry boundary. Simulation-only domain primitives.
#![forbid(unsafe_code)]

/// Validates a caller-provided block height against the last valid block height.
/// Does not query a node or authenticate a blockhash.
pub const fn blockhash_valid_at(current: u64, last_valid: u64) -> bool {
    current <= last_valid
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn last_valid_height_is_inclusive() {
        assert!(blockhash_valid_at(9, 10));
        assert!(blockhash_valid_at(10, 10));
        assert!(!blockhash_valid_at(11, 10));
        assert!(blockhash_valid_at(u64::MAX, u64::MAX));
    }
}
