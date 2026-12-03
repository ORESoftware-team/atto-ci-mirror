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
pub struct Money {
    asset: Asset,
    minor: i128,
}

impl Money {
    pub const fn new(asset: Asset, minor: i128) -> Self {
        Self { asset, minor }
    }

    pub const fn asset(self) -> Asset {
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
