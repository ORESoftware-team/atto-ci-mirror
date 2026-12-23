//! Integration tests exercising the public API of `ah-invoicing` as an
//! external crate would: std-only, deterministic, no crate internals.

use ah_invoicing::Status;

#[test]
fn happy_path_invoice_lifecycle_is_permitted() {
    assert!(Status::Draft.can_transition_to(Status::Issued));
    assert!(Status::Issued.can_transition_to(Status::PartPaid));
    assert!(Status::PartPaid.can_transition_to(Status::Paid));
}

#[test]
fn direct_settlement_and_void_branches_are_permitted() {
    // An issued invoice may be settled in one payment.
    assert!(Status::Issued.can_transition_to(Status::Paid));
    // Void is reachable from both Draft and Issued.
    assert!(Status::Draft.can_transition_to(Status::Void));
    assert!(Status::Issued.can_transition_to(Status::Void));
    // A part-paid invoice cannot be voided, only finished.
    assert!(!Status::PartPaid.can_transition_to(Status::Void));
}

#[test]
fn skips_and_backward_transitions_are_rejected() {
    // Draft cannot skip straight to PartPaid.
    assert!(!Status::Draft.can_transition_to(Status::PartPaid));
    // No self-transitions.
    assert!(!Status::Draft.can_transition_to(Status::Draft));
    assert!(!Status::Issued.can_transition_to(Status::Draft));
}

#[test]
fn terminal_states_have_no_outgoing_transitions() {
    assert!(!Status::Paid.can_transition_to(Status::PartPaid));
    assert!(!Status::Paid.can_transition_to(Status::Void));
    assert!(!Status::Void.can_transition_to(Status::Issued));
    assert!(!Status::Void.can_transition_to(Status::Paid));
}
