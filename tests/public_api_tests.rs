//! Integration tests exercising the public API of `ah-security` as an
//! external crate would: std-only, deterministic, no crate internals.

use ah_security::Evidence;

#[test]
fn fully_evidenced_release_passes() {
    let evidence = Evidence {
        tests: true,
        dependency_review: true,
        secret_scan: true,
        threat_review: true,
    };
    assert!(evidence.complete());
}

#[test]
fn default_evidence_is_incomplete() {
    assert!(!Evidence::default().complete());
}

#[test]
fn every_missing_field_fails_closed() {
    for mask in 0..16u8 {
        let evidence = Evidence {
            tests: mask & 1 != 0,
            dependency_review: mask & 2 != 0,
            secret_scan: mask & 4 != 0,
            threat_review: mask & 8 != 0,
        };
        assert_eq!(evidence.complete(), mask == 15);
    }
}
