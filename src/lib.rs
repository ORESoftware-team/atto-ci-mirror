//! Bank web feature availability. Capability metadata only, not authorization.
#![forbid(unsafe_code)]

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Capability {
    ResearchOverview,
    SyntheticAccount,
    OpenLiveAccount,
    MoveRealFunds,
}

impl Capability {
    pub const fn available_in_simulation(self) -> bool {
        match self {
            Self::ResearchOverview => true,
            Self::SyntheticAccount => true,
            Self::OpenLiveAccount => false,
            Self::MoveRealFunds => false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn capability_matrix() {
        let cases = [
            (Capability::ResearchOverview, true),
            (Capability::SyntheticAccount, true),
            (Capability::OpenLiveAccount, false),
            (Capability::MoveRealFunds, false),
        ];
        for (capability, expected) in cases {
            assert_eq!(capability.available_in_simulation(), expected);
        }
    }
}
