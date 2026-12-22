//! Integration tests exercising the public API of `ah-fraud-detection` as an
//! external crate would: std-only, deterministic, no crate internals.

use ah_fraud_detection::{Route, route};

#[test]
fn below_threshold_scores_route_no_signal() {
    assert_eq!(route(Some(0), 10), Route::NoSignal);
    assert_eq!(route(Some(9), 10), Route::NoSignal);
}

#[test]
fn missing_score_or_threshold_boundary_routes_to_review() {
    assert_eq!(route(None, 10), Route::HumanReview);
    assert_eq!(route(Some(10), 10), Route::HumanReview);
    assert_eq!(route(Some(u16::MAX), 10), Route::HumanReview);
}

#[test]
fn zero_threshold_always_routes_to_review() {
    assert_eq!(route(Some(0), 0), Route::HumanReview);
    assert_eq!(route(Some(u16::MAX), 0), Route::HumanReview);
    assert_eq!(route(None, 0), Route::HumanReview);
}
