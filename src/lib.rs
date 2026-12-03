//! Rail submission lifecycle. Simulation-only; not external authority.
#![forbid(unsafe_code)]

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Status {
    Prepared,
    Sent,
    Accepted,
    Rejected,
    Unknown,
}

impl Status {
    pub const fn can_transition_to(self, next: Self) -> bool {
        match self {
            Self::Prepared => matches!(next, Self::Sent | Self::Rejected),
            Self::Sent => matches!(next, Self::Accepted | Self::Rejected | Self::Unknown),
            Self::Accepted => false,
            Self::Rejected => false,
            Self::Unknown => matches!(next, Self::Accepted | Self::Rejected),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exhaustive_transition_matrix() {
        let states = [
            Status::Prepared,
            Status::Sent,
            Status::Accepted,
            Status::Rejected,
            Status::Unknown,
        ];
        let expected = [
            [false, true, false, true, false],
            [false, false, true, true, true],
            [false, false, false, false, false],
            [false, false, false, false, false],
            [false, false, true, true, false],
        ];
        for (i, from) in states.iter().enumerate() {
            for (j, to) in states.iter().enumerate() {
                assert_eq!(from.can_transition_to(*to), expected[i][j]);
            }
        }
    }
}
