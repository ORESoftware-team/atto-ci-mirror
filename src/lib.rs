//! Bank API route admission. Capability metadata only, not authorization.
#![forbid(unsafe_code)]

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Capability {
    Health,
    ReadSimulation,
    SimulateTransfer,
    LiveTransfer,
}

impl Capability {
    pub const fn available_in_simulation(self) -> bool {
        match self {
            Self::Health => true,
            Self::ReadSimulation => true,
            Self::SimulateTransfer => true,
            Self::LiveTransfer => false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn capability_matrix() {
        let cases = [
            (Capability::Health, true),
            (Capability::ReadSimulation, true),
            (Capability::SimulateTransfer, true),
            (Capability::LiveTransfer, false),
        ];
        for (capability, expected) in cases {
            assert_eq!(capability.available_in_simulation(), expected);
        }
    }
}
