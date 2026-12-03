//! Financing workflow capability gate. Capability metadata only, not authorization.
#![forbid(unsafe_code)]

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Capability {
    ResearchProposal,
    ValidateSimulation,
    OriginateLiveLoan,
    ReserveLiveEquity,
}

impl Capability {
    pub const fn available_in_simulation(self) -> bool {
        match self {
            Self::ResearchProposal => true,
            Self::ValidateSimulation => true,
            Self::OriginateLiveLoan => false,
            Self::ReserveLiveEquity => false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn capability_matrix() {
        let cases = [
            (Capability::ResearchProposal, true),
            (Capability::ValidateSimulation, true),
            (Capability::OriginateLiveLoan, false),
            (Capability::ReserveLiveEquity, false),
        ];
        for (capability, expected) in cases {
            assert_eq!(capability.available_in_simulation(), expected);
        }
    }
}
