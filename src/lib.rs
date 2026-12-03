//! Fail-closed log classification. Initial simulation-only domain primitives.
#![forbid(unsafe_code)]

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Classification {
    Public,
    Internal,
    Personal,
    Secret,
    Unknown,
}

/// Only explicitly public values may be emitted to public logs.
pub const fn public_log_allowed(classification: Classification) -> bool {
    matches!(classification, Classification::Public)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nonpublic_data_never_enters_public_log() {
        assert!(public_log_allowed(Classification::Public));
        for classification in [
            Classification::Internal,
            Classification::Personal,
            Classification::Secret,
            Classification::Unknown,
        ] {
            assert!(!public_log_allowed(classification));
        }
    }
}
