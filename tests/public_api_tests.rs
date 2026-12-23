//! Integration tests exercising the public API of `ah-cards` as an
//! external crate would: std-only, deterministic, no crate internals.

use ah_cards::Status;

#[test]
fn happy_path_authorization_lifecycle_is_permitted() {
    assert!(Status::Requested.can_transition_to(Status::Authorized));
    assert!(Status::Authorized.can_transition_to(Status::Captured));
}

#[test]
fn decline_and_reversal_branches_are_permitted() {
    assert!(Status::Requested.can_transition_to(Status::Declined));
    assert!(Status::Authorized.can_transition_to(Status::Reversed));
    // A reversal is not a decline.
    assert!(!Status::Authorized.can_transition_to(Status::Declined));
}

#[test]
fn skips_and_backward_transitions_are_rejected() {
    // Requested cannot skip straight to Captured.
    assert!(!Status::Requested.can_transition_to(Status::Captured));
    // No self-transitions.
    assert!(!Status::Requested.can_transition_to(Status::Requested));
    assert!(!Status::Authorized.can_transition_to(Status::Requested));
}

#[test]
fn terminal_states_have_no_outgoing_transitions() {
    assert!(!Status::Captured.can_transition_to(Status::Authorized));
    assert!(!Status::Captured.can_transition_to(Status::Reversed));
    assert!(!Status::Declined.can_transition_to(Status::Authorized));
    assert!(!Status::Reversed.can_transition_to(Status::Captured));
}
