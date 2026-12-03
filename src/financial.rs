//! Exact, simulation-only financial primitives.
#![forbid(unsafe_code)]

#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Hash)]
pub enum Asset {
    Usd,
    Eur,
    Gbp,
    Jpy,
    Bitcoin,
}

impl Asset {
    pub const fn decimals(self) -> u8 {
        match self {
            Self::Usd | Self::Eur | Self::Gbp => 2,
            Self::Jpy => 0,
            Self::Bitcoin => 8,
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum MoneyError {
    AssetMismatch,
    Overflow,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct IdentifiedMoney<A: Copy + Eq> {
    asset: A,
    minor: i128,
}

/// Compatibility alias for the original closed asset enum.
pub type Money = IdentifiedMoney<Asset>;

impl<A: Copy + Eq> IdentifiedMoney<A> {
    pub const fn new(asset: A, minor: i128) -> Self {
        Self { asset, minor }
    }

    pub const fn asset(self) -> A {
        self.asset
    }

    pub const fn minor(self) -> i128 {
        self.minor
    }

    pub fn checked_add(self, other: Self) -> Result<Self, MoneyError> {
        if self.asset != other.asset {
            return Err(MoneyError::AssetMismatch);
        }
        self.minor
            .checked_add(other.minor)
            .map(|minor| Self::new(self.asset, minor))
            .ok_or(MoneyError::Overflow)
    }

    pub fn checked_sub(self, other: Self) -> Result<Self, MoneyError> {
        if self.asset != other.asset {
            return Err(MoneyError::AssetMismatch);
        }
        self.minor
            .checked_sub(other.minor)
            .map(|minor| Self::new(self.asset, minor))
            .ok_or(MoneyError::Overflow)
    }

    pub fn checked_mul(self, factor: i128) -> Result<Self, MoneyError> {
        self.minor
            .checked_mul(factor)
            .map(|minor| Self::new(self.asset, minor))
            .ok_or(MoneyError::Overflow)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn currency_precision_and_mismatch() {
        assert_eq!(Asset::Bitcoin.decimals(), 8);
        assert_eq!(Asset::Jpy.decimals(), 0);
        let a = Money::new(Asset::Usd, 1);
        let b = Money::new(Asset::Eur, 1);
        assert_eq!(a.checked_add(b), Err(MoneyError::AssetMismatch));
        assert_eq!(a.checked_sub(b), Err(MoneyError::AssetMismatch));
    }

    #[test]
    fn overflow_is_never_wrapped() {
        let max = Money::new(Asset::Usd, i128::MAX);
        let min = Money::new(Asset::Usd, i128::MIN);
        let one = Money::new(Asset::Usd, 1);
        assert_eq!(max.checked_add(one), Err(MoneyError::Overflow));
        assert_eq!(min.checked_sub(one), Err(MoneyError::Overflow));
        assert_eq!(min.checked_mul(-1), Err(MoneyError::Overflow));
    }

    #[test]
    fn exhaustive_small_domain_round_trip_and_commutativity() {
        for asset in [
            Asset::Usd,
            Asset::Eur,
            Asset::Gbp,
            Asset::Jpy,
            Asset::Bitcoin,
        ] {
            for x in -32..=32 {
                for y in -32..=32 {
                    let a = Money::new(asset, x);
                    let b = Money::new(asset, y);
                    assert_eq!(a.checked_add(b), b.checked_add(a));
                    assert_eq!(a.checked_add(b).unwrap().checked_sub(b), Ok(a));
                }
            }
        }
    }
}

/// Explicit rounding for division of integer minor units.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Rounding {
    TowardZero,
    Floor,
    Ceiling,
    NearestEven,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DivisionError {
    NonPositiveDivisor,
    Overflow,
}

impl<A: Copy + Eq> IdentifiedMoney<A> {
    /// Divide minor units by a strictly positive integer, preserving asset identity.
    /// The divisor is dimensionless. No currency conversion or intermediate multiplication.
    pub fn checked_div_round(
        self,
        divisor: i128,
        rounding: Rounding,
    ) -> Result<Self, DivisionError> {
        if divisor <= 0 {
            return Err(DivisionError::NonPositiveDivisor);
        }
        let q = self.minor / divisor;
        let r = self.minor % divisor;
        if r == 0 {
            return Ok(Self::new(self.asset, q));
        }
        // Since |r| < divisor <= i128::MAX, abs and subtraction are safe.
        let magnitude = r.abs();
        let complement = divisor - magnitude;
        let adjust = match rounding {
            Rounding::TowardZero => false,
            Rounding::Floor => r < 0,
            Rounding::Ceiling => r > 0,
            Rounding::NearestEven => {
                magnitude > complement || (magnitude == complement && q % 2 != 0)
            }
        };
        let minor = if adjust {
            q.checked_add(r.signum()).ok_or(DivisionError::Overflow)?
        } else {
            q
        };
        Ok(Self::new(self.asset, minor))
    }
}

#[cfg(test)]
mod division_tests {
    use super::*;

    #[test]
    fn explicit_rounding_and_signed_ties() {
        use Rounding::*;
        for (n, d, expected) in [
            (5, 2, [2, 2, 3, 2]),
            (7, 2, [3, 3, 4, 4]),
            (-5, 2, [-2, -3, -2, -2]),
            (-7, 2, [-3, -4, -3, -4]),
            (2, 3, [0, 0, 1, 1]),
            (-2, 3, [0, -1, 0, -1]),
            (0, 3, [0, 0, 0, 0]),
        ] {
            for (mode, value) in [TowardZero, Floor, Ceiling, NearestEven]
                .into_iter()
                .zip(expected)
            {
                assert_eq!(
                    Money::new(Asset::Eur, n).checked_div_round(d, mode),
                    Ok(Money::new(Asset::Eur, value))
                );
            }
        }
    }

    #[test]
    fn extreme_amounts_and_invalid_divisors() {
        use Rounding::*;
        for n in [i128::MIN, -1, 0, 1, i128::MAX] {
            let money = Money::new(Asset::Bitcoin, n);
            for mode in [TowardZero, Floor, Ceiling, NearestEven] {
                assert_eq!(money.checked_div_round(1, mode), Ok(money));
                for d in [i128::MIN, -1, 0] {
                    assert_eq!(
                        money.checked_div_round(d, mode),
                        Err(DivisionError::NonPositiveDivisor)
                    );
                }
            }
        }
        let min = Money::new(Asset::Usd, i128::MIN);
        assert_eq!(
            min.checked_div_round(i128::MAX, Floor),
            Ok(Money::new(Asset::Usd, -2))
        );
        assert_eq!(
            min.checked_div_round(i128::MAX, NearestEven),
            Ok(Money::new(Asset::Usd, -1))
        );
        assert_eq!(
            Money::new(Asset::Usd, i128::MAX - 1).checked_div_round(i128::MAX, NearestEven),
            Ok(Money::new(Asset::Usd, 1))
        );
    }

    #[test]
    fn exhaustive_small_domain_against_distance_oracle() {
        use Rounding::*;
        for n in -64_i128..=64 {
            for d in 1_i128..=32 {
                let money = Money::new(Asset::Gbp, n);
                let mut candidates: Vec<i128> = (-65..=65).collect();
                candidates.sort_by_key(|k| ((n - k * d).abs(), k.abs() % 2));
                let nearest = candidates[0];
                let floor = (-65..=65).filter(|k| k * d <= n).max().unwrap();
                let ceil = (-65..=65).filter(|k| k * d >= n).min().unwrap();
                let trunc = if n < 0 { ceil } else { floor };
                for (mode, expected) in [
                    (TowardZero, trunc),
                    (Floor, floor),
                    (Ceiling, ceil),
                    (NearestEven, nearest),
                ] {
                    assert_eq!(
                        money.checked_div_round(d, mode),
                        Ok(Money::new(Asset::Gbp, expected))
                    );
                }
            }
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RatioError {
    NegativeNumerator,
    NonPositiveDenominator,
    Overflow,
}

// Return the exact unsigned quotient and remainder of a*b/d without forming a*b.
// Every processed prefix of b is nonnegative, so an overflowing quotient
// cannot become representable in a later iteration.
fn unsigned_mul_div(a: u128, b: u128, d: u128) -> Option<(u128, u128)> {
    let aq = a / d;
    let ar = a % d;
    let mut q = 0_u128;
    let mut r = 0_u128;
    for bit in (0..128).rev() {
        q = q.checked_mul(2)?;
        if r >= d - r {
            r -= d - r;
            q = q.checked_add(1)?;
        } else {
            r += r;
        }
        if (b >> bit) & 1 != 0 {
            q = q.checked_add(aq)?;
            if r >= d - ar {
                r -= d - ar;
                q = q.checked_add(1)?;
            } else {
                r += ar;
            }
        }
    }
    Some((q, r))
}

impl<A: Copy + Eq> IdentifiedMoney<A> {
    /// Scale by a nonnegative dimensionless numerator and positive denominator.
    /// Only the final rounded signed amount must fit in i128.
    pub fn checked_scale_ratio(
        self,
        numerator: i128,
        denominator: i128,
        rounding: Rounding,
    ) -> Result<Self, RatioError> {
        if numerator < 0 {
            return Err(RatioError::NegativeNumerator);
        }
        if denominator <= 0 {
            return Err(RatioError::NonPositiveDenominator);
        }
        let d = denominator as u128;
        let (q, r) = unsigned_mul_div(self.minor.unsigned_abs(), numerator as u128, d)
            .ok_or(RatioError::Overflow)?;
        let negative = self.minor < 0;
        let adjust = r != 0
            && match rounding {
                Rounding::TowardZero => false,
                Rounding::Floor => negative,
                Rounding::Ceiling => !negative,
                Rounding::NearestEven => r > d - r || (r == d - r && q % 2 != 0),
            };
        let magnitude = q
            .checked_add(u128::from(adjust))
            .ok_or(RatioError::Overflow)?;
        let minor = if negative && magnitude == (1_u128 << 127) {
            i128::MIN
        } else {
            let signed = i128::try_from(magnitude).map_err(|_| RatioError::Overflow)?;
            if negative { -signed } else { signed }
        };
        Ok(Self::new(self.asset, minor))
    }
}

#[cfg(test)]
mod ratio_tests {
    use super::*;

    #[test]
    fn small_ratios_match_direct_product_and_qualified_division() {
        use Rounding::*;
        for amount in -32..=32 {
            let money = Money::new(Asset::Usd, amount);
            for numerator in 0..=16 {
                for denominator in 1..=16 {
                    for mode in [TowardZero, Floor, Ceiling, NearestEven] {
                        let expected = money
                            .checked_mul(numerator)
                            .unwrap()
                            .checked_div_round(denominator, mode)
                            .unwrap();
                        assert_eq!(
                            money.checked_scale_ratio(numerator, denominator, mode),
                            Ok(expected)
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn wide_products_can_have_representable_quotients() {
        use Rounding::*;
        for amount in [i128::MIN, -1, 0, 1, i128::MAX] {
            let money = Money::new(Asset::Bitcoin, amount);
            for mode in [TowardZero, Floor, Ceiling, NearestEven] {
                assert_eq!(
                    money.checked_scale_ratio(i128::MAX, i128::MAX, mode),
                    Ok(money)
                );
                assert_eq!(
                    money.checked_scale_ratio(0, i128::MAX, mode),
                    Ok(Money::new(Asset::Bitcoin, 0))
                );
            }
        }
        let max = Money::new(Asset::Usd, i128::MAX);
        let min = Money::new(Asset::Usd, i128::MIN);
        assert_eq!(
            max.checked_scale_ratio(2, 1, TowardZero),
            Err(RatioError::Overflow)
        );
        assert_eq!(
            min.checked_scale_ratio(2, 1, TowardZero),
            Err(RatioError::Overflow)
        );
        assert_eq!(
            max.checked_scale_ratio(-1, 1, TowardZero),
            Err(RatioError::NegativeNumerator)
        );
        assert_eq!(
            max.checked_scale_ratio(1, 0, TowardZero),
            Err(RatioError::NonPositiveDenominator)
        );
        assert_eq!(
            min.checked_scale_ratio(1, -1, TowardZero),
            Err(RatioError::NonPositiveDenominator)
        );
    }
}
