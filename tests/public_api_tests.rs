//! Integration tests exercising the public API of `ah-bank-partners` as an
//! external crate would: std-only, deterministic, no crate internals.

use ah_bank_partners::Capability;

#[test]
fn fixture_and_sandbox_paths_are_available() {
    assert!(Capability::SyntheticFixture.available_in_simulation());
    assert!(Capability::SandboxRead.available_in_simulation());
}

#[test]
fn live_partner_rail_is_not_available_in_simulation() {
    assert!(!Capability::LiveRail.available_in_simulation());
}

#[test]
fn live_account_ops_are_not_available_in_simulation() {
    assert!(!Capability::LiveAccount.available_in_simulation());
}

#[test]
fn capability_matrix_is_exhaustive_and_stable() {
    let cases = [
        (Capability::SyntheticFixture, true),
        (Capability::SandboxRead, true),
        (Capability::LiveRail, false),
        (Capability::LiveAccount, false),
    ];
    // Every variant appears exactly once and its admission is pinned.
    for (capability, expected) in cases {
        assert_eq!(capability.available_in_simulation(), expected);
    }
}
