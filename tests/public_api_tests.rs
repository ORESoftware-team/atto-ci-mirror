//! Integration tests exercising the public API of `ah-observability` as an
//! external crate would: std-only, deterministic, no crate internals.

use ah_observability::Counters;

#[test]
fn fresh_counters_start_at_zero() {
    let counters = Counters::default();
    assert_eq!(counters.succeeded, 0);
    assert_eq!(counters.failed, 0);
}

#[test]
fn record_increments_exactly_one_counter() {
    let mut counters = Counters::default();
    assert_eq!(counters.record(true), Some(()));
    assert_eq!(counters.record(true), Some(()));
    assert_eq!(counters.record(false), Some(()));
    assert_eq!(
        counters,
        Counters {
            succeeded: 2,
            failed: 1,
        }
    );
}

#[test]
fn exhausted_counter_reports_none_and_does_not_wrap() {
    let mut counters = Counters {
        succeeded: u64::MAX,
        failed: 0,
    };
    assert_eq!(counters.record(true), None);
    assert_eq!(counters.succeeded, u64::MAX);
    // The failure counter is independent and still records.
    assert_eq!(counters.record(false), Some(()));
    assert_eq!(counters.failed, 1);
}

#[test]
fn counters_are_copy_semantics_safe() {
    let mut counters = Counters::default();
    counters.record(true);
    let snapshot = counters; // Copy
    assert_eq!(counters.record(false), Some(()));
    // The snapshot is unaffected by later records.
    assert_eq!(snapshot.failed, 0);
    assert_eq!(counters.failed, 1);
}
