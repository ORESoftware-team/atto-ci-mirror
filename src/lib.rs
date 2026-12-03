//! Underwriting review lifecycle. Simulation-only; not external authority.
#![forbid(unsafe_code)]

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Status {
    Draft,
    EvidenceReady,
    Review,
    Recommended,
    Declined,
}

impl Status {
    pub const fn can_transition_to(self, next: Self) -> bool {
        match self {
            Self::Draft => matches!(next, Self::EvidenceReady),
            Self::EvidenceReady => matches!(next, Self::Review),
            Self::Review => matches!(next, Self::Recommended | Self::Declined),
            Self::Recommended => false,
            Self::Declined => false,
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
            Status::EvidenceReady,
            Status::Review,
            Status::Recommended,
            Status::Declined,
        ];
        let expected = [
            [false, true, false, false, false],
            [false, false, true, false, false],
            [false, false, false, true, true],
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
