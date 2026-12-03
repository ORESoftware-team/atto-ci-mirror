//! Exact rational conversion. Simulation-only domain primitives.
#![forbid(unsafe_code)]

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Error {
    InvalidRate,
    Overflow,
    Inexact,
}

/// Exact minor-unit conversion only. Fractional results are rejected, not rounded.
pub fn convert_exact(amount: u128, numerator: u128, denominator: u128) -> Result<u128, Error> {
    if numerator == 0 || denominator == 0 {
        return Err(Error::InvalidRate);
    }
    let product = amount.checked_mul(numerator).ok_or(Error::Overflow)?;
    if product % denominator != 0 {
        return Err(Error::Inexact);
    }
    Ok(product / denominator)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_invalid_fractional_and_overflowing_rates() {
        assert_eq!(convert_exact(1, 0, 1), Err(Error::InvalidRate));
        assert_eq!(convert_exact(1, 1, 0), Err(Error::InvalidRate));
        assert_eq!(convert_exact(1, 1, 2), Err(Error::Inexact));
        assert_eq!(convert_exact(u128::MAX, 2, 2), Err(Error::Overflow));
        assert_eq!(convert_exact(10, 3, 2), Ok(15));
    }
}
