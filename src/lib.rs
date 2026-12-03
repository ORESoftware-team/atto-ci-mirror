//! Reconciliation outcomes. Simulation-only domain primitives.
#![forbid(unsafe_code)]

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Outcome {
    Matched,
    MissingInternal,
    MissingExternal,
    AmountMismatch,
    MissingBoth,
}

pub fn compare(internal: Option<i128>, external: Option<i128>) -> Outcome {
    match (internal, external) {
        (Some(a), Some(b)) if a == b => Outcome::Matched,
        (Some(_), Some(_)) => Outcome::AmountMismatch,
        (None, Some(_)) => Outcome::MissingInternal,
        (Some(_), None) => Outcome::MissingExternal,
        (None, None) => Outcome::MissingBoth,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_and_mismatch_never_match() {
        assert_eq!(compare(None, None), Outcome::MissingBoth);
        assert_eq!(compare(None, Some(0)), Outcome::MissingInternal);
        assert_eq!(compare(Some(0), None), Outcome::MissingExternal);
        assert_eq!(
            compare(Some(i128::MIN), Some(i128::MAX)),
            Outcome::AmountMismatch
        );
        assert_eq!(compare(Some(-1), Some(-1)), Outcome::Matched);
    }
}
