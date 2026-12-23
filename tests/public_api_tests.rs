//! Integration tests exercising the public API of `ah-reconciliation` as an
//! external crate would: std-only, deterministic, no crate internals.

use ah_reconciliation::{Outcome, compare};

#[test]
fn equal_amounts_match() {
    assert_eq!(compare(Some(0), Some(0)), Outcome::Matched);
    assert_eq!(compare(Some(-1), Some(-1)), Outcome::Matched);
    assert_eq!(compare(Some(i128::MIN), Some(i128::MIN)), Outcome::Matched);
}

#[test]
fn unequal_amounts_mismatch_without_ordering() {
    assert_eq!(compare(Some(1), Some(2)), Outcome::AmountMismatch);
    assert_eq!(compare(Some(2), Some(1)), Outcome::AmountMismatch);
    assert_eq!(
        compare(Some(i128::MIN), Some(i128::MAX)),
        Outcome::AmountMismatch
    );
}

#[test]
fn each_side_missing_maps_to_its_own_outcome() {
    assert_eq!(compare(None, Some(7)), Outcome::MissingInternal);
    assert_eq!(compare(Some(7), None), Outcome::MissingExternal);
    assert_eq!(compare(None, None), Outcome::MissingBoth);
}

#[test]
fn zero_is_present_not_missing() {
    // A recorded zero must not be confused with an absent side.
    assert_eq!(compare(Some(0), None), Outcome::MissingExternal);
    assert_eq!(compare(Some(0), Some(0)), Outcome::Matched);
}
