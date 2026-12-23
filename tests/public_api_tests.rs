//! Integration tests exercising the public API of `ah-wealth` as an
//! external crate would: std-only, deterministic, no crate internals.

use ah_wealth::Capability;

#[test]
fn research_and_synthetic_capabilities_are_available() {
    assert!(Capability::ResearchOverview.available_in_simulation());
    assert!(Capability::SyntheticPortfolio.available_in_simulation());
}

#[test]
fn live_trading_capability_is_not_available_in_simulation() {
    assert!(!Capability::TradeLive.available_in_simulation());
}

#[test]
fn customer_asset_capability_is_not_available_in_simulation() {
    assert!(!Capability::AcceptCustomerAssets.available_in_simulation());
}

#[test]
fn capability_matrix_is_exhaustive_and_stable() {
    let cases = [
        (Capability::ResearchOverview, true),
        (Capability::SyntheticPortfolio, true),
        (Capability::TradeLive, false),
        (Capability::AcceptCustomerAssets, false),
    ];
    for (capability, expected) in cases {
        assert_eq!(capability.available_in_simulation(), expected);
    }
}
