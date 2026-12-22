//! Integration tests exercising the public API of `ah-fault-injection` as an
//! external crate would: std-only, deterministic, no crate internals.

use ah_fault_injection::Schedule;
use std::num::NonZeroU64;

#[test]
fn fault_fires_exactly_once_at_configured_index() {
    let mut schedule = Schedule::new(NonZeroU64::new(3).unwrap());
    let mut seen = 0;
    for expected in [false, false, true, false, false, false] {
        assert_eq!(schedule.advance(), Some(expected));
        if expected {
            seen += 1;
        }
    }
    assert_eq!(seen, 1);
}

#[test]
fn first_event_index_faults_immediately() {
    let mut schedule = Schedule::new(NonZeroU64::new(1).unwrap());
    assert_eq!(schedule.advance(), Some(true));
    assert_eq!(schedule.advance(), Some(false));
}

#[test]
fn independently_constructed_schedules_are_reproducible() {
    let mut left = Schedule::new(NonZeroU64::new(2).unwrap());
    let mut right = Schedule::new(NonZeroU64::new(2).unwrap());
    for _ in 0..5 {
        assert_eq!(left.advance(), right.advance());
    }
}
