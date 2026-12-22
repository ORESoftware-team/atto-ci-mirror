//! Integration tests exercising the public API of `ah-privacy` as an
//! external crate would: std-only, deterministic, no crate internals.

use ah_privacy::{Classification, public_log_allowed};

#[test]
fn only_public_classification_is_emitted() {
    assert!(public_log_allowed(Classification::Public));
}

#[test]
fn every_other_classification_is_withheld() {
    for classification in [
        Classification::Internal,
        Classification::Personal,
        Classification::Secret,
        Classification::Unknown,
    ] {
        assert!(!public_log_allowed(classification));
    }
}

#[test]
fn unknown_fails_closed_like_secret() {
    assert!(!public_log_allowed(Classification::Unknown));
    assert!(!public_log_allowed(Classification::Secret));
    assert!(public_log_allowed(Classification::Public));
}
