//! Integration tests exercising the public API of `ah-blockchain-solana` as
//! an external crate would: std-only, deterministic, no crate internals.

use ah_blockchain_solana::blockhash_valid_at;

#[test]
fn earlier_or_equal_height_is_valid() {
    assert!(blockhash_valid_at(0, 0));
    assert!(blockhash_valid_at(5, 10));
    assert!(blockhash_valid_at(10, 10));
}

#[test]
fn later_height_is_invalid() {
    assert!(!blockhash_valid_at(11, 10));
    assert!(!blockhash_valid_at(u64::MAX, u64::MAX - 1));
}

#[test]
fn boundary_height_is_inclusive() {
    assert!(blockhash_valid_at(u64::MAX, u64::MAX));
}
