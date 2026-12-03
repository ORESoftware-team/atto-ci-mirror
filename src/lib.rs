//! Security release gate. Initial simulation-only domain primitives.
#![forbid(unsafe_code)]

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Evidence {
    pub tests: bool,
    pub dependency_review: bool,
    pub secret_scan: bool,
    pub threat_review: bool,
}

impl Evidence {
    /// Technical evidence is necessary, never sufficient for production approval.
    pub const fn complete(self) -> bool {
        self.tests && self.dependency_review && self.secret_scan && self.threat_review
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_evidence_fails_closed() {
        for mask in 0..16 {
            let evidence = Evidence {
                tests: mask & 1 != 0,
                dependency_review: mask & 2 != 0,
                secret_scan: mask & 4 != 0,
                threat_review: mask & 8 != 0,
            };
            assert_eq!(evidence.complete(), mask == 15);
        }
    }
}
