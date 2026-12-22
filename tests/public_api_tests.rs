//! Integration tests exercising the public API of `ah-credit-risk` as an
//! external crate would: std-only, deterministic, no crate internals.

use ah_credit_risk::within_limit;

#[test]
fn exposure_at_or_below_limit_is_admitted() {
    assert!(within_limit(4, 6, 10));
    assert!(within_limit(10, 0, 10));
    assert!(within_limit(0, 0, 0));
}

#[test]
fn exposure_above_limit_is_rejected() {
    assert!(!within_limit(4, 7, 10));
    assert!(!within_limit(11, 0, 10));
}

#[test]
fn overflow_fails_closed() {
    assert!(!within_limit(u128::MAX, 1, u128::MAX));
    assert!(!within_limit(u128::MAX, u128::MAX, u128::MAX));
}
