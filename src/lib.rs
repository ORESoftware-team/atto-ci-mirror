//! Evidence review lifecycle. Initial simulation-only domain primitives.
#![forbid(unsafe_code)]

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Status {
    Missing,
    Submitted,
    Reviewed,
    Rejected,
}

/// A reviewed item is evidence of review, not legal or regulatory approval.
pub const fn evidence_reviewed(status: Status) -> bool {
    matches!(status, Status::Reviewed)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn incomplete_or_rejected_evidence_does_not_pass() {
        assert!(!evidence_reviewed(Status::Missing));
        assert!(!evidence_reviewed(Status::Submitted));
        assert!(!evidence_reviewed(Status::Rejected));
        assert!(evidence_reviewed(Status::Reviewed));
    }
}
