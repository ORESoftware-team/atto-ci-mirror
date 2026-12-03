#![forbid(unsafe_code)]
pub mod assets;
pub mod authorization;
pub mod currencies;
pub mod financial;
pub mod ledger;
pub mod lending;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn checked_amount_posts_to_balanced_book() {
        let money = financial::Money::new(financial::Asset::Usd, 2_000_000);
        let proposal = lending::Proposal {
            principal_usd_cents: u64::try_from(money.minor()).unwrap(),
            new_equity_bps: 50,
        };
        assert!(lending::validate(proposal, 50).is_ok());
        assert!(lending::validate(proposal, 51).is_err());
        let mut book = ledger::Ledger::default();
        let postings = [
            ledger::Posting {
                account: 1,
                asset: 1,
                minor: money.minor(),
            },
            ledger::Posting {
                account: 2,
                asset: 1,
                minor: -money.minor(),
            },
        ];
        book.post(1, &postings).unwrap();
        book.post(1, &postings).unwrap();
        assert_eq!(book.balance(1, 1), money.minor());
        assert_eq!(book.balance(2, 1), -money.minor());
        let p = authorization::Principal {
            entity: 1,
            account: 1,
        };
        assert!(!authorization::permits(
            p,
            1,
            1,
            authorization::Action::OriginateLoan
        ));
    }
}
