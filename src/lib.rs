//! Checked position valuation. Simulation-only domain primitives.
#![forbid(unsafe_code)]

/// Valuation in caller-supplied minor units. No price lookup or rounding.
pub fn value(quantity: u128, unit_price: u128) -> Option<u128> {
    quantity.checked_mul(unit_price)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn valuation_is_exact_or_overflow() {
        assert_eq!(value(0, u128::MAX), Some(0));
        assert_eq!(value(3, 7), Some(21));
        assert_eq!(value(u128::MAX, 2), None);
    }
}
