//! Simulation escrow lifecycle. Initial simulation-only domain primitives.
#![forbid(unsafe_code)]

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum State {
    Proposed,
    Held,
    Released,
    Returned,
    Disputed,
}

impl State {
    pub const fn can_transition_to(self, next: Self) -> bool {
        match self {
            Self::Proposed => matches!(next, Self::Held),
            Self::Held => matches!(next, Self::Released | Self::Returned | Self::Disputed),
            Self::Disputed => matches!(next, Self::Released | Self::Returned),
            Self::Released | Self::Returned => false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn release_requires_hold_and_is_terminal() {
        assert!(!State::Proposed.can_transition_to(State::Released));
        assert!(State::Held.can_transition_to(State::Released));
        assert!(!State::Released.can_transition_to(State::Returned));
        assert!(!State::Returned.can_transition_to(State::Released));
        assert!(State::Disputed.can_transition_to(State::Returned));
    }
}
