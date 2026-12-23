//! Integration tests exercising the public API of `ah-payment-rails` as an
//! external crate would: std-only, deterministic, no crate internals.

use ah_payment_rails::Status;

#[test]
fn happy_path_submission_lifecycle_is_permitted() {
    assert!(Status::Prepared.can_transition_to(Status::Sent));
    assert!(Status::Sent.can_transition_to(Status::Accepted));
}

#[test]
fn rejection_and_unknown_outcome_branches_are_permitted() {
    assert!(Status::Prepared.can_transition_to(Status::Rejected));
    // A sent rail may end in an unknown outcome, which is not terminal.
    assert!(Status::Sent.can_transition_to(Status::Unknown));
    // Unknown resolves to a settled state.
    assert!(Status::Unknown.can_transition_to(Status::Accepted));
    assert!(Status::Unknown.can_transition_to(Status::Rejected));
}

#[test]
fn skips_and_backward_transitions_are_rejected() {
    // Prepared cannot skip straight to Sent's outcomes.
    assert!(!Status::Prepared.can_transition_to(Status::Accepted));
    assert!(!Status::Prepared.can_transition_to(Status::Unknown));
    // No self-transitions.
    assert!(!Status::Prepared.can_transition_to(Status::Prepared));
}

#[test]
fn settled_states_are_terminal_but_unknown_is_not() {
    assert!(!Status::Accepted.can_transition_to(Status::Sent));
    assert!(!Status::Accepted.can_transition_to(Status::Unknown));
    assert!(!Status::Rejected.can_transition_to(Status::Sent));
    // Unknown is the one non-settled state with outgoing edges.
    assert!(Status::Unknown.can_transition_to(Status::Accepted));
}
