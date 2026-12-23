//! Integration tests exercising the public API of `ah-private-credit` as an
//! external crate would: std-only, deterministic, no crate internals.

use ah_private_credit::Status;

#[test]
fn happy_path_review_lifecycle_is_permitted() {
    assert!(Status::Proposed.can_transition_to(Status::Reviewed));
    assert!(Status::Reviewed.can_transition_to(Status::ApprovedSimulation));
}

#[test]
fn decline_is_reachable_only_from_reviewed() {
    assert!(Status::Reviewed.can_transition_to(Status::Declined));
    // A proposal must be reviewed before it can be declined.
    assert!(!Status::Proposed.can_transition_to(Status::Declined));
}

#[test]
fn skips_and_backward_transitions_are_rejected() {
    // Proposed cannot skip straight to ApprovedSimulation.
    assert!(!Status::Proposed.can_transition_to(Status::ApprovedSimulation));
    // No self-transitions.
    assert!(!Status::Proposed.can_transition_to(Status::Proposed));
    assert!(!Status::Reviewed.can_transition_to(Status::Proposed));
}

#[test]
fn terminal_states_have_no_outgoing_transitions() {
    assert!(!Status::ApprovedSimulation.can_transition_to(Status::Reviewed));
    assert!(!Status::ApprovedSimulation.can_transition_to(Status::Declined));
    assert!(!Status::Declined.can_transition_to(Status::Proposed));
    assert!(!Status::Declined.can_transition_to(Status::ApprovedSimulation));
}
