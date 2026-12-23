//! Integration tests exercising the public API of `ah-financial` as an
//! external crate would: std-only, deterministic, no crate internals.

use ah_financial::Capability;

#[test]
fn research_and_simulation_capabilities_are_available() {
    assert!(Capability::ResearchProposal.available_in_simulation());
    assert!(Capability::ValidateSimulation.available_in_simulation());
}

#[test]
fn live_origination_capabilities_are_not_available() {
    assert!(!Capability::OriginateLiveLoan.available_in_simulation());
    assert!(!Capability::ReserveLiveEquity.available_in_simulation());
}

#[test]
fn live_capabilities_are_distinct_from_each_other() {
    assert_ne!(Capability::OriginateLiveLoan, Capability::ReserveLiveEquity);
    assert!(!Capability::ReserveLiveEquity.available_in_simulation());
}

#[test]
fn capability_matrix_is_exhaustive_and_stable() {
    let cases = [
        (Capability::ResearchProposal, true),
        (Capability::ValidateSimulation, true),
        (Capability::OriginateLiveLoan, false),
        (Capability::ReserveLiveEquity, false),
    ];
    for (capability, expected) in cases {
        assert_eq!(capability.available_in_simulation(), expected);
    }
}
