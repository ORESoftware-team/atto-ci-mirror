//! Integration tests exercising the public API of `ah-transactions` as an
//! external crate would: std-only, deterministic, no crate internals.

use ah_transactions::Status;

#[test]
fn forward_lifecycle_transitions_are_permitted() {
    assert!(Status::Pending.can_transition_to(Status::Authorized));
    assert!(Status::Authorized.can_transition_to(Status::Posted));
}

#[test]
fn rejection_is_reachable_from_both_open_states() {
    assert!(Status::Pending.can_transition_to(Status::Rejected));
    assert!(Status::Authorized.can_transition_to(Status::Rejected));
}

#[test]
fn skips_and_backward_transitions_are_rejected() {
    // Pending cannot skip straight to Posted.
    assert!(!Status::Pending.can_transition_to(Status::Posted));
    // No self-transitions.
    assert!(!Status::Pending.can_transition_to(Status::Pending));
    assert!(!Status::Authorized.can_transition_to(Status::Pending));
}

#[test]
fn terminal_states_have_no_outgoing_transitions() {
    // A posted transaction is immutable; correction is a new transaction.
    assert!(!Status::Posted.can_transition_to(Status::Authorized));
    assert!(!Status::Posted.can_transition_to(Status::Rejected));
    assert!(!Status::Rejected.can_transition_to(Status::Posted));
    assert!(!Status::Rejected.can_transition_to(Status::Pending));
}
