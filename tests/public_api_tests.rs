//! Integration tests exercising the public API of `ah-blockchain-bitcoin` as
//! an external crate would: std-only, deterministic, no crate internals.

use ah_blockchain_bitcoin::fee_sats;

#[test]
fn fee_is_the_product_of_size_and_rate() {
    assert_eq!(fee_sats(200, 5), Some(1000));
    assert_eq!(fee_sats(1, 1), Some(1));
}

#[test]
fn zero_size_or_zero_rate_is_rejected() {
    assert_eq!(fee_sats(0, 1), None);
    assert_eq!(fee_sats(1, 0), None);
    assert_eq!(fee_sats(0, 0), None);
}

#[test]
fn overflowing_fee_is_rejected() {
    assert_eq!(fee_sats(u64::MAX, 2), None);
    assert_eq!(fee_sats(u64::MAX, u64::MAX), None);
}
