//! Integration tests exercising the public API of `ah-equity` as an
//! external crate would: std-only, deterministic, no crate internals.

use ah_equity::Status;

#[test]
fn forward_lifecycle_transitions_are_permitted() {
    assert!(Status::Proposed.can_transition_to(Status::Reviewed));
    assert!(Status::Reviewed.can_transition_to(Status::Recorded));
}

#[test]
fn cancellation_is_reachable_from_both_open_states() {
    assert!(Status::Proposed.can_transition_to(Status::Cancelled));
    assert!(Status::Reviewed.can_transition_to(Status::Cancelled));
}

#[test]
fn skips_and_backward_transitions_are_rejected() {
    assert!(!Status::Proposed.can_transition_to(Status::Recorded));
    assert!(!Status::Proposed.can_transition_to(Status::Proposed));
    assert!(!Status::Reviewed.can_transition_to(Status::Proposed));
    assert!(!Status::Cancelled.can_transition_to(Status::Proposed));
}

#[test]
fn terminal_states_have_no_outgoing_transitions() {
    assert!(!Status::Recorded.can_transition_to(Status::Reviewed));
    assert!(!Status::Recorded.can_transition_to(Status::Cancelled));
    assert!(!Status::Cancelled.can_transition_to(Status::Recorded));
    assert!(!Status::Cancelled.can_transition_to(Status::Cancelled));
}
