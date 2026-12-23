//! Integration tests exercising the public API of `ah-platform-sdk` as an
//! external crate would: std-only, deterministic, no crate internals.

use ah_platform_sdk::{Operation, Outcome, may_retry};

#[test]
fn not_sent_is_always_retryable() {
    assert!(may_retry(Operation::Read, Outcome::NotSent));
    assert!(may_retry(Operation::Mutation, Outcome::NotSent));
}

#[test]
fn only_uncertain_reads_are_retried() {
    assert!(may_retry(Operation::Read, Outcome::Uncertain));
    assert!(!may_retry(Operation::Mutation, Outcome::Uncertain));
}

#[test]
fn settled_outcomes_are_never_retried() {
    for outcome in [Outcome::Rejected, Outcome::Completed] {
        for operation in [Operation::Read, Operation::Mutation] {
            assert!(!may_retry(operation, outcome));
        }
    }
}

#[test]
fn classification_is_const_evaluable() {
    // The full contract holds in a const context, not just at runtime.
    const fn classify() -> (bool, bool, bool, bool) {
        (
            may_retry(Operation::Read, Outcome::Uncertain),
            may_retry(Operation::Mutation, Outcome::Uncertain),
            may_retry(Operation::Mutation, Outcome::NotSent),
            may_retry(Operation::Read, Outcome::Completed),
        )
    }
    const EXPECTED: (bool, bool, bool, bool) = (true, false, true, false);
    assert_eq!(classify(), EXPECTED);
}
