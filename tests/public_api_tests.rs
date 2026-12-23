//! Integration tests exercising the public API of `ah-merchant` as an
//! external crate would: std-only, deterministic, no crate internals.

use ah_merchant::Status;

#[test]
fn happy_path_onboarding_lifecycle_is_permitted() {
    assert!(Status::Draft.can_transition_to(Status::Submitted));
    assert!(Status::Submitted.can_transition_to(Status::Reviewed));
    assert!(Status::Reviewed.can_transition_to(Status::Suspended));
}

#[test]
fn rejection_is_reachable_only_from_submitted() {
    assert!(Status::Submitted.can_transition_to(Status::Rejected));
    // Draft must be submitted before a decision is possible.
    assert!(!Status::Draft.can_transition_to(Status::Rejected));
    // A rejected merchant cannot be reviewed afterwards.
    assert!(!Status::Rejected.can_transition_to(Status::Reviewed));
}

#[test]
fn skips_and_backward_transitions_are_rejected() {
    // Draft cannot skip to Reviewed.
    assert!(!Status::Draft.can_transition_to(Status::Reviewed));
    // No self-transitions.
    assert!(!Status::Draft.can_transition_to(Status::Draft));
    assert!(!Status::Submitted.can_transition_to(Status::Draft));
}

#[test]
fn terminal_states_have_no_outgoing_transitions() {
    assert!(!Status::Rejected.can_transition_to(Status::Suspended));
    assert!(!Status::Rejected.can_transition_to(Status::Submitted));
    assert!(!Status::Suspended.can_transition_to(Status::Reviewed));
    assert!(!Status::Suspended.can_transition_to(Status::Rejected));
}
