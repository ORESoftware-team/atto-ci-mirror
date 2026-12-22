//! Integration tests exercising the public API of `ah-fx` as an
//! external crate would: std-only, deterministic, no crate internals.

use ah_fx::{Error, convert_exact};

#[test]
fn exact_conversions_succeed() {
    assert_eq!(convert_exact(10, 3, 2), Ok(15));
    assert_eq!(convert_exact(7, 1, 1), Ok(7));
    assert_eq!(convert_exact(0, 5, 3), Ok(0));
}

#[test]
fn degenerate_rates_are_invalid() {
    assert_eq!(convert_exact(1, 0, 1), Err(Error::InvalidRate));
    assert_eq!(convert_exact(1, 1, 0), Err(Error::InvalidRate));
    assert_eq!(convert_exact(5, 0, 0), Err(Error::InvalidRate));
}

#[test]
fn inexact_and_overflowing_results_are_rejected() {
    assert_eq!(convert_exact(1, 1, 2), Err(Error::Inexact));
    assert_eq!(convert_exact(10, 1, 3), Err(Error::Inexact));
    assert_eq!(convert_exact(u128::MAX, 2, 2), Err(Error::Overflow));
}
