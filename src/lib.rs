//! Bank operation admission. Capability metadata only, not authorization.
#![forbid(unsafe_code)]

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Capability {
    ReadSimulation,
    SimulateTransfer,
    LiveDeposit,
    LiveWithdrawal,
}

impl Capability {
    pub const fn available_in_simulation(self) -> bool {
        match self {
            Self::ReadSimulation => true,
            Self::SimulateTransfer => true,
            Self::LiveDeposit => false,
            Self::LiveWithdrawal => false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn capability_matrix() {
        let cases = [
            (Capability::ReadSimulation, true),
            (Capability::SimulateTransfer, true),
            (Capability::LiveDeposit, false),
            (Capability::LiveWithdrawal, false),
        ];
        for (capability, expected) in cases {
            assert_eq!(capability.available_in_simulation(), expected);
        }
    }
}
