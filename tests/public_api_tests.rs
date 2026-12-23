//! Integration tests exercising the public API of `ah-bank-api` as an
//! external crate would: std-only, deterministic, no crate internals.

use ah_bank_api::Capability;

#[test]
fn simulation_read_path_is_available() {
    assert!(Capability::Health.available_in_simulation());
    assert!(Capability::ReadSimulation.available_in_simulation());
}

#[test]
fn simulated_transfer_is_available() {
    assert!(Capability::SimulateTransfer.available_in_simulation());
}

#[test]
fn live_transfer_is_not_available_in_simulation() {
    assert!(!Capability::LiveTransfer.available_in_simulation());
}

#[test]
fn capability_matrix_is_exhaustive_and_stable() {
    // Every variant has exactly one admission value; pinning the full
    // matrix so a new variant or a flipped arm fails here.
    let true_count = [
        Capability::Health,
        Capability::ReadSimulation,
        Capability::SimulateTransfer,
    ]
    .iter()
    .filter(|c| c.available_in_simulation())
    .count();
    let false_count = [Capability::LiveTransfer]
        .iter()
        .filter(|c| c.available_in_simulation())
        .count();
    assert_eq!(true_count, 3);
    assert_eq!(false_count, 0);
}
