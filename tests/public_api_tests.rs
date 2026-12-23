//! Integration tests exercising the public API of `ah-bank` as an
//! external crate would: std-only, deterministic, no crate internals.

use ah_bank::Capability;

#[test]
fn simulation_operations_are_available() {
    assert!(Capability::ReadSimulation.available_in_simulation());
    assert!(Capability::SimulateTransfer.available_in_simulation());
}

#[test]
fn live_deposit_is_not_available_in_simulation() {
    assert!(!Capability::LiveDeposit.available_in_simulation());
}

#[test]
fn live_withdrawal_is_not_available_in_simulation() {
    assert!(!Capability::LiveWithdrawal.available_in_simulation());
}

#[test]
fn capability_matrix_is_exhaustive_and_stable() {
    let cases = [
        (Capability::ReadSimulation, true),
        (Capability::SimulateTransfer, true),
        (Capability::LiveDeposit, false),
        (Capability::LiveWithdrawal, false),
    ];
    for (capability, expected) in cases {
        assert_eq!(capability.available_in_simulation(), expected);
    }
}
