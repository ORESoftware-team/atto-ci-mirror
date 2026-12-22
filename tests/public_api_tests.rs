//! Integration tests exercising the public API of `ah-blockchain-ethereum` as
//! an external crate would: std-only, deterministic, no crate internals.

use ah_blockchain_ethereum::{SEPOLIA_CHAIN_ID, max_fee_wei, supported_chain};

#[test]
fn only_sepolia_chain_is_supported() {
    assert!(supported_chain(SEPOLIA_CHAIN_ID));
    assert!(!supported_chain(1));
    assert!(!supported_chain(0));
}

#[test]
fn max_fee_is_gas_limit_times_rate() {
    assert_eq!(max_fee_wei(21_000, 2), Some(42_000));
    assert_eq!(max_fee_wei(0, u128::MAX), Some(0));
}

#[test]
fn overflowing_max_fee_is_rejected() {
    assert_eq!(max_fee_wei(u128::MAX, 2), None);
    assert_eq!(max_fee_wei(u128::MAX, u128::MAX), None);
}
