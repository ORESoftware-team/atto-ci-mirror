//! Private credit review lifecycle. Simulation-only; not external authority.
#![forbid(unsafe_code)]

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Status {
    Proposed,
    Reviewed,
    ApprovedSimulation,
    Declined,
}

impl Status {
    pub const fn can_transition_to(self, next: Self) -> bool {
        match self {
            Self::Proposed => matches!(next, Self::Reviewed),
            Self::Reviewed => matches!(next, Self::ApprovedSimulation | Self::Declined),
            Self::ApprovedSimulation => false,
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
            Status::Proposed,
            Status::Reviewed,
            Status::ApprovedSimulation,
            Status::Declined,
        ];
        let expected = [
            [false, true, false, false],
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
