//! Request retry classification. Simulation-only domain primitives.
#![forbid(unsafe_code)]

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Operation {
    Read,
    Mutation,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Outcome {
    NotSent,
    Uncertain,
    Rejected,
    Completed,
}

/// An uncertain mutation is never automatically retried by this SDK primitive.
pub const fn may_retry(operation: Operation, outcome: Outcome) -> bool {
    match outcome {
        Outcome::NotSent => true,
        Outcome::Uncertain => matches!(operation, Operation::Read),
        Outcome::Rejected | Outcome::Completed => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unknown_mutation_is_not_replayed() {
        assert!(!may_retry(Operation::Mutation, Outcome::Uncertain));
        assert!(may_retry(Operation::Read, Outcome::Uncertain));
        assert!(may_retry(Operation::Mutation, Outcome::NotSent));
        assert!(!may_retry(Operation::Read, Outcome::Completed));
        assert!(!may_retry(Operation::Read, Outcome::Rejected));
    }
}
