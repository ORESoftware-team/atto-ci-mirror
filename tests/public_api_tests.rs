//! Integration tests exercising the public API of `ah-investments` as an
//! external crate would: std-only, deterministic, no crate internals.

use ah_investments::Status;

#[test]
fn happy_path_order_lifecycle_is_permitted() {
    assert!(Status::Draft.can_transition_to(Status::Reviewed));
    assert!(Status::Reviewed.can_transition_to(Status::Simulated));
}

#[test]
fn cancellation_is_reachable_from_both_open_states() {
    assert!(Status::Draft.can_transition_to(Status::Cancelled));
    assert!(Status::Reviewed.can_transition_to(Status::Cancelled));
}

#[test]
fn skips_and_backward_transitions_are_rejected() {
    // Draft cannot skip straight to Simulated.
    assert!(!Status::Draft.can_transition_to(Status::Simulated));
    // No self-transitions.
    assert!(!Status::Draft.can_transition_to(Status::Draft));
    assert!(!Status::Reviewed.can_transition_to(Status::Draft));
}

#[test]
fn terminal_states_have_no_outgoing_transitions() {
    assert!(!Status::Simulated.can_transition_to(Status::Reviewed));
    assert!(!Status::Simulated.can_transition_to(Status::Cancelled));
    assert!(!Status::Cancelled.can_transition_to(Status::Draft));
    assert!(!Status::Cancelled.can_transition_to(Status::Simulated));
}
