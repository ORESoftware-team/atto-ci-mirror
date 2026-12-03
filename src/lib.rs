//! Card authorization lifecycle. Simulation-only; not external authority.
#![forbid(unsafe_code)]

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Status {
    Requested,
    Authorized,
    Captured,
    Declined,
    Reversed,
}

impl Status {
    pub const fn can_transition_to(self, next: Self) -> bool {
        match self {
            Self::Requested => matches!(next, Self::Authorized | Self::Declined),
            Self::Authorized => matches!(next, Self::Captured | Self::Reversed),
            Self::Captured => false,
            Self::Declined => false,
            Self::Reversed => false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exhaustive_transition_matrix() {
        let states = [
            Status::Requested,
            Status::Authorized,
            Status::Captured,
            Status::Declined,
            Status::Reversed,
        ];
        let expected = [
            [false, true, false, true, false],
            [false, false, true, false, true],
            [false, false, false, false, false],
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
