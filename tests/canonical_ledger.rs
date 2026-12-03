use ah_platform_conformance::currencies::{AssetId, Fiat, Network};
use ah_platform_conformance::financial::{IdentifiedMoney, Rounding};
use ah_platform_conformance::ledger::{EntityLedger, Error, IdentifiedPosting};

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
struct Entity(u64);
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
struct Account(u64);
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
struct Operation(u64);

type Book = EntityLedger<Entity, Account, AssetId, Operation>;

fn posting(account: u64, money: IdentifiedMoney<AssetId>) -> IdentifiedPosting<Account, AssetId> {
    IdentifiedPosting {
        account: Account(account),
        asset: money.asset(),
        minor: money.minor(),
    }
}

#[test]
fn typed_amounts_post_and_replay_without_cross_entity_or_asset_effects() {
    let ids = [
        AssetId::Fiat(Fiat::Usd),
        AssetId::Fiat(Fiat::Eur),
        AssetId::Fiat(Fiat::Gbp),
        AssetId::Fiat(Fiat::Jpy),
        AssetId::Native(Network::BitcoinMainnet),
        AssetId::Native(Network::BitcoinSignet),
        AssetId::Native(Network::EthereumMainnet),
        AssetId::Native(Network::EthereumSepolia),
    ];
    let mut book = Book::default();
    for (i, id) in ids.into_iter().enumerate() {
        let op = Operation(i as u64 + 1);
        let amount = IdentifiedMoney::new(id, 125)
            .checked_scale_ratio(1, 2, Rounding::NearestEven)
            .unwrap();
        let debit = amount.checked_mul(-1).unwrap();
        let entries = [posting(1, debit), posting(2, amount)];
        assert_eq!(book.post(Entity(1), op, &entries), Ok(()));
        assert_eq!(book.post(Entity(1), op, &entries), Ok(()));
        assert_eq!(book.post(Entity(2), op, &entries), Ok(()));
        assert_eq!(
            book.post(Entity(1), op, &[posting(1, amount), posting(2, debit)]),
            Err(Error::IdConflict)
        );
        for entity in [Entity(1), Entity(2)] {
            assert_eq!(book.balance(entity, Account(1), id), -62);
            assert_eq!(book.balance(entity, Account(2), id), 62);
        }
        assert_eq!(book.balance(Entity(3), Account(1), id), 0);
    }
    for left in ids {
        for right in ids {
            if left == right {
                continue;
            }
            let entries = [
                posting(1, IdentifiedMoney::new(left, -1)),
                posting(2, IdentifiedMoney::new(right, 1)),
            ];
            assert_eq!(
                book.post(Entity(1), Operation(100), &entries),
                Err(Error::Unbalanced)
            );
        }
    }
    for id in ids {
        assert_eq!(book.balance(Entity(1), Account(1), id), -62);
        assert_eq!(book.balance(Entity(1), Account(2), id), 62);
    }
}
