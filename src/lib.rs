//! Audit sequence admission. Simulation-only domain primitives.
#![forbid(unsafe_code)]

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Error {
    GapOrReplay,
    Exhausted,
}

#[derive(Default)]
pub struct Sequence {
    last: u64,
}

impl Sequence {
    pub const fn last(&self) -> u64 {
        self.last
    }

    pub fn admit(&mut self, next: u64) -> Result<(), Error> {
        let expected = self.last.checked_add(1).ok_or(Error::Exhausted)?;
        if next != expected {
            return Err(Error::GapOrReplay);
        }
        self.last = next;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gaps_and_replays_do_not_mutate() {
        let mut sequence = Sequence::default();
        assert_eq!(sequence.admit(2), Err(Error::GapOrReplay));
        assert_eq!(sequence.last(), 0);
        assert_eq!(sequence.admit(1), Ok(()));
        assert_eq!(sequence.admit(1), Err(Error::GapOrReplay));
        assert_eq!(sequence.last(), 1);
    }

    #[test]
    fn sequence_does_not_wrap() {
        let mut sequence = Sequence { last: u64::MAX };
        assert_eq!(sequence.admit(0), Err(Error::Exhausted));
        assert_eq!(sequence.last(), u64::MAX);
    }
}
