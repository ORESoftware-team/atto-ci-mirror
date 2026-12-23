//! Integration tests exercising the public API of `ah-underwriting` as an
//! external crate would: std-only, deterministic, no crate internals.

use ah_underwriting::Status;

#[test]
fn happy_path_review_chain_is_permitted() {
    assert!(Status::Draft.can_transition_to(Status::EvidenceReady));
    assert!(Status::EvidenceReady.can_transition_to(Status::Review));
    assert!(Status::Review.can_transition_to(Status::Recommended));
}

#[test]
fn decline_is_reachable_only_from_review() {
    assert!(Status::Review.can_transition_to(Status::Declined));
    // Evidence must be gathered and review started before a decline.
    assert!(!Status::Draft.can_transition_to(Status::Declined));
    assert!(!Status::EvidenceReady.can_transition_to(Status::Declined));
}

#[test]
fn skips_and_backward_transitions_are_rejected() {
    // Draft cannot skip to Review.
    assert!(!Status::Draft.can_transition_to(Status::Review));
    // No self-transitions.
    assert!(!Status::Draft.can_transition_to(Status::Draft));
    assert!(!Status::Review.can_transition_to(Status::EvidenceReady));
}

#[test]
fn terminal_states_have_no_outgoing_transitions() {
    assert!(!Status::Recommended.can_transition_to(Status::Review));
    assert!(!Status::Recommended.can_transition_to(Status::Declined));
    assert!(!Status::Declined.can_transition_to(Status::Review));
    assert!(!Status::Declined.can_transition_to(Status::Recommended));
}
