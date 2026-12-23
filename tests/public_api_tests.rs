//! Integration tests exercising the public API of `ah-audit` as an
//! external crate would: std-only, deterministic, no crate internals.

use ah_audit::{Error, Sequence};

#[test]
fn fresh_sequence_starts_at_zero() {
    let sequence = Sequence::default();
    assert_eq!(sequence.last(), 0);
}

#[test]
fn consecutive_admission_extends_the_sequence() {
    let mut sequence = Sequence::default();
    assert_eq!(sequence.admit(1), Ok(()));
    assert_eq!(sequence.admit(2), Ok(()));
    assert_eq!(sequence.admit(3), Ok(()));
    assert_eq!(sequence.last(), 3);
}

#[test]
fn gaps_and_replays_are_rejected_without_mutation() {
    let mut sequence = Sequence::default();
    // Gap: skips entry 1.
    assert_eq!(sequence.admit(2), Err(Error::GapOrReplay));
    assert_eq!(sequence.last(), 0);
    assert_eq!(sequence.admit(1), Ok(()));
    // Replay: entry 1 already admitted.
    assert_eq!(sequence.admit(1), Err(Error::GapOrReplay));
    // Out-of-order admission is also a gap.
    assert_eq!(sequence.admit(1), Err(Error::GapOrReplay));
    assert_eq!(sequence.last(), 1);
}

#[test]
fn admission_is_monotonic_after_many_steps() {
    let mut sequence = Sequence::default();
    for expected in 1..=100u64 {
        assert_eq!(sequence.admit(expected), Ok(()));
        assert_eq!(sequence.last(), expected);
    }
    assert_eq!(sequence.admit(100), Err(Error::GapOrReplay));
    assert_eq!(sequence.last(), 100);
}
