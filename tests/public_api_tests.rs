//! Integration tests exercising the public API of `ah-bank-web` as an
//! external crate would: std-only, deterministic, no crate internals.

use ah_bank_web::Capability;

#[test]
fn research_and_synthetic_capabilities_are_available() {
    assert!(Capability::ResearchOverview.available_in_simulation());
    assert!(Capability::SyntheticAccount.available_in_simulation());
}

#[test]
fn live_account_capability_is_not_available_in_simulation() {
    assert!(!Capability::OpenLiveAccount.available_in_simulation());
}

#[test]
fn real_funds_capability_is_not_available_in_simulation() {
    assert!(!Capability::MoveRealFunds.available_in_simulation());
}

#[test]
fn capability_matrix_is_exhaustive_and_stable() {
    let cases = [
        (Capability::ResearchOverview, true),
        (Capability::SyntheticAccount, true),
        (Capability::OpenLiveAccount, false),
        (Capability::MoveRealFunds, false),
    ];
    for (capability, expected) in cases {
        assert_eq!(capability.available_in_simulation(), expected);
    }
}
