//! Checked liquidity headroom. Simulation-only domain primitives.
#![forbid(unsafe_code)]

/// Returns available liquidity after reserving obligations, or None on invalid inputs.
pub fn available(cash: i128, reserved: i128) -> Option<i128> {
    if cash < 0 || reserved < 0 || reserved > cash {
        return None;
    }
    cash.checked_sub(reserved)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn liquidity_cannot_be_created_by_negative_reserves() {
        assert_eq!(available(10, -1), None);
        assert_eq!(available(-1, 0), None);
        assert_eq!(available(10, 11), None);
        assert_eq!(available(10, 10), Some(0));
        assert_eq!(available(i128::MAX, 1), Some(i128::MAX - 1));
    }
}
