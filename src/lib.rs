//! Merchant onboarding lifecycle. Simulation-only; not external authority.
#![forbid(unsafe_code)]

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Status {
    Draft,
    Submitted,
    Reviewed,
    Rejected,
    Suspended,
}

impl Status {
    pub const fn can_transition_to(self, next: Self) -> bool {
        match self {
            Self::Draft => matches!(next, Self::Submitted),
            Self::Submitted => matches!(next, Self::Reviewed | Self::Rejected),
            Self::Reviewed => matches!(next, Self::Suspended),
            Self::Rejected => false,
            Self::Suspended => false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exhaustive_transition_matrix() {
        let states = [
            Status::Draft,
            Status::Submitted,
            Status::Reviewed,
            Status::Rejected,
            Status::Suspended,
        ];
        let expected = [
            [false, true, false, false, false],
            [false, false, true, true, false],
            [false, false, false, false, true],
            [false, false, false, false, false],
            [false, false, false, false, false],
        ];
        for (i, from) in states.iter().enumerate() {
            for (j, to) in states.iter().enumerate() {
                assert_eq!(from.can_transition_to(*to), expected[i][j]);
            }
        }
    }
}
