//! Integration tests exercising the public API of `ah-bank-treasury` as an
//! external crate would: std-only, deterministic, no crate internals.

use ah_bank_treasury::available;

#[test]
fn available_liquidity_is_cash_minus_reserved() {
    assert_eq!(available(10, 3), Some(7));
    assert_eq!(available(10, 10), Some(0));
    assert_eq!(available(i128::MAX, 1), Some(i128::MAX - 1));
}

#[test]
fn negative_or_overreserved_inputs_are_rejected() {
    assert_eq!(available(10, -1), None);
    assert_eq!(available(-1, 0), None);
    assert_eq!(available(10, 11), None);
}

#[test]
fn zero_boundaries_are_valid_not_rejections() {
    // Zero cash with zero reserves is exactly balanced, not invalid; only a
    // reserve strictly greater than the cash (or any negative input) is None.
    assert_eq!(available(0, 0), Some(0));
    assert_eq!(available(0, 1), None);
    assert_eq!(available(i128::MIN, 0), None);
}
