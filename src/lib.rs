//! Deterministic review routing. Initial simulation-only domain primitives.
#![forbid(unsafe_code)]

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Route {
    NoSignal,
    HumanReview,
}

/// Threshold routing for a synthetic signal. Never approves or declines payments.
pub fn route(score: Option<u16>, threshold: u16) -> Route {
    match score {
        Some(score) if threshold > 0 && score < threshold => Route::NoSignal,
        _ => Route::HumanReview,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_data_and_threshold_boundary_require_review() {
        assert_eq!(route(None, 10), Route::HumanReview);
        assert_eq!(route(Some(0), 0), Route::HumanReview);
        assert_eq!(route(Some(9), 10), Route::NoSignal);
        assert_eq!(route(Some(10), 10), Route::HumanReview);
        assert_eq!(route(Some(u16::MAX), 10), Route::HumanReview);
    }
}
