//! Wealth workflow capability gate. Capability metadata only, not authorization.
#![forbid(unsafe_code)]

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Capability {
    ResearchOverview,
    SyntheticPortfolio,
    TradeLive,
    AcceptCustomerAssets,
}

impl Capability {
    pub const fn available_in_simulation(self) -> bool {
        match self {
            Self::ResearchOverview => true,
            Self::SyntheticPortfolio => true,
            Self::TradeLive => false,
            Self::AcceptCustomerAssets => false,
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
            (Capability::SyntheticPortfolio, true),
            (Capability::TradeLive, false),
            (Capability::AcceptCustomerAssets, false),
        ];
        for (capability, expected) in cases {
            assert_eq!(capability.available_in_simulation(), expected);
        }
    }
}
