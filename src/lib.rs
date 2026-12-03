//! Checked outcome counters. Initial simulation-only domain primitives.
#![forbid(unsafe_code)]

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Counters {
    pub succeeded: u64,
    pub failed: u64,
}

impl Counters {
    /// Aggregate outcomes without recording payloads or identities.
    pub fn record(&mut self, success: bool) -> Option<()> {
        let count = if success {
            &mut self.succeeded
        } else {
            &mut self.failed
        };
        *count = count.checked_add(1)?;
        Some(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn overflow_does_not_wrap_or_change_other_counter() {
        let mut counters = Counters {
            succeeded: u64::MAX,
            failed: 0,
        };
        assert_eq!(counters.record(true), None);
        assert_eq!(counters.record(false), Some(()));
        assert_eq!(counters.succeeded, u64::MAX);
        assert_eq!(counters.failed, 1);
    }
}
