//! Effect acknowledgement lifecycle. Initial simulation-only domain primitives.
#![forbid(unsafe_code)]

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum State {
    Pending,
    Dispatching,
    Uncertain,
    Confirmed,
    Rejected,
}

impl State {
    /// Unknown outcomes may be reconciled, never blindly dispatched again.
    pub const fn can_transition_to(self, next: Self) -> bool {
        match self {
            Self::Pending => matches!(next, Self::Dispatching),
            Self::Dispatching => {
                matches!(next, Self::Uncertain | Self::Confirmed | Self::Rejected)
            }
            Self::Uncertain => matches!(next, Self::Confirmed | Self::Rejected),
            Self::Confirmed | Self::Rejected => false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn uncertain_effect_is_not_redispatched() {
        assert!(State::Dispatching.can_transition_to(State::Uncertain));
        assert!(!State::Uncertain.can_transition_to(State::Dispatching));
        assert!(State::Uncertain.can_transition_to(State::Confirmed));
        assert!(!State::Confirmed.can_transition_to(State::Pending));
        assert!(!State::Rejected.can_transition_to(State::Pending));
    }
}

pub mod journal;
