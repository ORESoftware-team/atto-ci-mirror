#![forbid(unsafe_code)]

pub const MIN_USD_CENTS: u64 = 2_000_000;
pub const MAX_USD_CENTS: u64 = 5_000_000;
pub const MAX_EQUITY_BPS: u16 = 100;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Error {
    AmountOutOfRange,
    EquityCapExceeded,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Proposal {
    pub principal_usd_cents: u64,
    pub new_equity_bps: u16,
}

/// Validates a proposed commitment against a caller-supplied aggregate.
/// This does not originate credit or reserve equity.
pub fn validate(proposal: Proposal, existing_affiliate_bps: u16) -> Result<(), Error> {
    if !(MIN_USD_CENTS..=MAX_USD_CENTS).contains(&proposal.principal_usd_cents) {
        return Err(Error::AmountOutOfRange);
    }
    let total = existing_affiliate_bps
        .checked_add(proposal.new_equity_bps)
        .ok_or(Error::EquityCapExceeded)?;
    if total > MAX_EQUITY_BPS {
        return Err(Error::EquityCapExceeded);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn amount_boundaries_and_debt_only() {
        for (amount, accepted) in [
            (MIN_USD_CENTS - 1, false),
            (MIN_USD_CENTS, true),
            (MAX_USD_CENTS, true),
            (MAX_USD_CENTS + 1, false),
        ] {
            let p = Proposal {
                principal_usd_cents: amount,
                new_equity_bps: 0,
            };
            assert_eq!(validate(p, 0).is_ok(), accepted);
        }
    }

    #[test]
    fn all_small_equity_combinations_match_cap() {
        for existing in 0..=101 {
            for new in 0..=101 {
                let p = Proposal {
                    principal_usd_cents: MIN_USD_CENTS,
                    new_equity_bps: new,
                };
                assert_eq!(validate(p, existing).is_ok(), existing + new <= 100);
            }
        }
    }

    #[test]
    fn rejects_equity_overflow() {
        let p = Proposal {
            principal_usd_cents: MIN_USD_CENTS,
            new_equity_bps: 1,
        };
        assert_eq!(validate(p, u16::MAX), Err(Error::EquityCapExceeded));
    }
}
