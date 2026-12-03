//! Investment order lifecycle. Simulation-only; not external authority.
#![forbid(unsafe_code)]

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Status {
    Draft,
    Reviewed,
    Simulated,
    Cancelled,
}

impl Status {
    pub const fn can_transition_to(self, next: Self) -> bool {
        match self {
            Self::Draft => matches!(next, Self::Reviewed | Self::Cancelled),
            Self::Reviewed => matches!(next, Self::Simulated | Self::Cancelled),
            Self::Simulated => false,
            Self::Cancelled => false,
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
            Status::Reviewed,
            Status::Simulated,
            Status::Cancelled,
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
