//! Integration tests exercising the public API of `ah-compliance` as an
//! external crate would: std-only, deterministic, no crate internals.

use ah_compliance::{Status, evidence_reviewed};

#[test]
fn reviewed_evidence_passes() {
    assert!(evidence_reviewed(Status::Reviewed));
}

#[test]
fn every_non_reviewed_status_fails_closed() {
    assert!(!evidence_reviewed(Status::Missing));
    assert!(!evidence_reviewed(Status::Submitted));
    assert!(!evidence_reviewed(Status::Rejected));
}

#[test]
fn status_values_are_copy_and_comparable() {
    let status = Status::Submitted;
    let copied = status;
    assert_eq!(status, copied);
    assert_ne!(status, Status::Reviewed);
}
