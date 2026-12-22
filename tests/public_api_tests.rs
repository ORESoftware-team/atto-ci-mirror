//! Integration tests exercising the public API of `ah-onchain-monitor` as an
//! external crate would: std-only, deterministic, no crate internals.

use ah_onchain_monitor::{Observation, confirmations};

#[test]
fn included_block_counts_confirmations_from_one() {
    assert_eq!(
        confirmations(Observation::Included { height: 10 }, 10),
        Some(1)
    );
    assert_eq!(
        confirmations(Observation::Included { height: 8 }, 10),
        Some(3)
    );
    assert_eq!(
        confirmations(Observation::Included { height: 5 }, u64::MAX),
        Some(u64::MAX - 4)
    );
}

#[test]
fn unseen_or_reorged_observations_have_no_confirmations() {
    assert_eq!(confirmations(Observation::Unseen, 10), None);
    assert_eq!(confirmations(Observation::Reorged, 10), None);
}

#[test]
fn tip_before_inclusion_is_not_countable() {
    assert_eq!(
        confirmations(Observation::Included { height: 11 }, 10),
        None
    );
}
