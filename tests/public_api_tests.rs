//! Integration tests exercising the public API of `ah-wealth-risk` as an
//! external crate would: std-only, deterministic, no crate internals.

use ah_wealth_risk::within_limit;

#[test]
fn concentration_at_or_below_limit_passes() {
    assert!(within_limit(25, 100, 2500));
    assert!(within_limit(0, 100, 0));
    assert!(within_limit(1, 100, 10_000));
}

#[test]
fn excess_concentration_is_rejected() {
    assert!(!within_limit(26, 100, 2500));
    assert!(!within_limit(101, 100, 10_000));
}

#[test]
fn invalid_portfolio_or_limit_fails_closed() {
    assert!(!within_limit(0, 0, 2500));
    assert!(!within_limit(101, 100, 2500));
    assert!(!within_limit(1, 100, 10_001));
    assert!(!within_limit(u128::MAX, u128::MAX, 10_000));
}
