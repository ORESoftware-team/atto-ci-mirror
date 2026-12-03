//! Partner adapter capability gate. Capability metadata only, not authorization.
#![forbid(unsafe_code)]

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Capability {
    SyntheticFixture,
    SandboxRead,
    LiveRail,
    LiveAccount,
}

impl Capability {
    pub const fn available_in_simulation(self) -> bool {
        match self {
            Self::SyntheticFixture => true,
            Self::SandboxRead => true,
            Self::LiveRail => false,
            Self::LiveAccount => false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn capability_matrix() {
        let cases = [
            (Capability::SyntheticFixture, true),
            (Capability::SandboxRead, true),
            (Capability::LiveRail, false),
            (Capability::LiveAccount, false),
        ];
        for (capability, expected) in cases {
            assert_eq!(capability.available_in_simulation(), expected);
        }
    }
}
