//! Integration tests exercising the public API of `ah-portfolio` as an
//! external crate would: std-only, deterministic, no crate internals.

use ah_portfolio::value;

#[test]
fn exact_valuation_multiples_quantity_and_price() {
    assert_eq!(value(3, 7), Some(21));
    assert_eq!(value(0, u128::MAX), Some(0));
    assert_eq!(value(u128::MAX, 1), Some(u128::MAX));
}

#[test]
fn overflowing_valuation_is_reported_as_none() {
    assert_eq!(value(u128::MAX, 2), None);
    assert_eq!(value(u128::MAX, u128::MAX), None);
}

#[test]
fn zero_price_valuates_to_zero() {
    assert_eq!(value(1_000_000, 0), Some(0));
}
