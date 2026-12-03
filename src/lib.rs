//! Invoice lifecycle. Simulation-only; not external authority.
#![forbid(unsafe_code)]

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Status {
    Draft,
    Issued,
    PartPaid,
    Paid,
    Void,
}

impl Status {
    pub const fn can_transition_to(self, next: Self) -> bool {
        match self {
            Self::Draft => matches!(next, Self::Issued | Self::Void),
            Self::Issued => matches!(next, Self::PartPaid | Self::Paid | Self::Void),
            Self::PartPaid => matches!(next, Self::Paid),
            Self::Paid => false,
            Self::Void => false,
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
            Status::Issued,
            Status::PartPaid,
            Status::Paid,
            Status::Void,
        ];
        let expected = [
            [false, true, false, false, true],
            [false, false, true, true, true],
            [false, false, false, true, false],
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
