//! Transaction lifecycle. Simulation-only domain primitives.
#![forbid(unsafe_code)]

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Status {
    Pending,
    Authorized,
    Posted,
    Rejected,
}

impl Status {
    /// A posted transaction is immutable; correction requires a new transaction.
    pub const fn can_transition_to(self, next: Self) -> bool {
        matches!(
            (self, next),
            (Self::Pending, Self::Authorized | Self::Rejected)
                | (Self::Authorized, Self::Posted | Self::Rejected)
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exhaustive_transition_matrix() {
        let states = [
            Status::Pending,
            Status::Authorized,
            Status::Posted,
            Status::Rejected,
        ];
        let expected = [
            [false, true, false, true],
            [false, false, true, true],
            [false, false, false, false],
            [false, false, false, false],
        ];
        for (i, from) in states.iter().enumerate() {
            for (j, to) in states.iter().enumerate() {
                assert_eq!(from.can_transition_to(*to), expected[i][j]);
            }
        }
    }
}
