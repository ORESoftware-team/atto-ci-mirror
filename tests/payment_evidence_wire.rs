//! Cross-repository canonical binding qualification; no live receipt or ledger.
#[allow(dead_code)]
#[path = "../snapshots/payment_evidence/payment.rs"]
mod payment;
#[allow(dead_code)]
#[path = "../snapshots/payment_evidence/planning.rs"]
mod planning;

use payment::{Command, Key};
use planning::{Accounts, Admission, PlannedPayment};

#[test]
fn actual_planner_matches_signed_receipt_fixture() {
    let fixture = include_str!("../snapshots/payment_evidence/evidence_fixture.rs");
    let expected_hex = fixture
        .lines()
        .find_map(|line| line.strip_prefix("const PLAN_HEX: &str = \""))
        .and_then(|line| line.strip_suffix("\";"))
        .expect("upstream fixture must provide exact plan bytes");
    let expected: Vec<u8> = expected_hex
        .as_bytes()
        .chunks_exact(2)
        .map(|pair| u8::from_str_radix(std::str::from_utf8(pair).unwrap(), 16).unwrap())
        .collect();
    let mut payment = PlannedPayment::new(
        Key {
            entity: 1,
            payment: 2,
            asset: 3,
        },
        Accounts {
            available: 10,
            reserved: 11,
            captured: 12,
            settled: 13,
        },
    )
    .unwrap();
    let Admission::New(plan) = payment
        .begin(payment.context(), 1, Command::Authorize(7))
        .unwrap()
    else {
        panic!("expected new plan")
    };
    assert_eq!(plan.binding(), expected);
}
