//! Ethereum Sepolia chain and gas bounds. Simulation-only domain primitives.
#![forbid(unsafe_code)]

pub const SEPOLIA_CHAIN_ID: u64 = 11_155_111;

/// Testnet-only chain gate; not a transaction or signature validator.
pub const fn supported_chain(chain_id: u64) -> bool {
    chain_id == SEPOLIA_CHAIN_ID
}

pub fn max_fee_wei(gas_limit: u128, max_fee_per_gas: u128) -> Option<u128> {
    gas_limit.checked_mul(max_fee_per_gas)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mainnet_and_overflow_are_rejected() {
        assert!(!supported_chain(1));
        assert!(supported_chain(SEPOLIA_CHAIN_ID));
        assert_eq!(max_fee_wei(21_000, 2), Some(42_000));
        assert_eq!(max_fee_wei(u128::MAX, 2), None);
    }
}
