//! Deterministic one-shot fault schedule. Initial simulation-only domain primitives.
#![forbid(unsafe_code)]

use std::num::NonZeroU64;

/// Simulation only. A configured event index fails once; exhaustion cannot wrap.
pub struct Schedule {
    next: u64,
    fail_at: NonZeroU64,
}

impl Schedule {
    pub const fn new(fail_at: NonZeroU64) -> Self {
        Self { next: 0, fail_at }
    }

    pub fn advance(&mut self) -> Option<bool> {
        self.next = self.next.checked_add(1)?;
        Some(self.next == self.fail_at.get())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reproducible_fault_occurs_only_at_configured_index() {
        let mut left = Schedule::new(NonZeroU64::new(3).unwrap());
        let mut right = Schedule::new(NonZeroU64::new(3).unwrap());
        for expected in [false, false, true, false, false] {
            assert_eq!(left.advance(), Some(expected));
            assert_eq!(right.advance(), Some(expected));
        }
    }
}
