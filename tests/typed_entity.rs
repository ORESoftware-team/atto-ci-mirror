use ah_ledger::{EntityLedger, Error, IdentifiedPosting, Ledger, Posting};

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
struct Entity(u64);
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
struct Account(u64);
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
struct Operation(u64);
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
enum Asset {
    Usd,
    BitcoinMainnet,
    BitcoinSignet,
}

type Book = EntityLedger<Entity, Account, Asset, Operation>;
fn posting(account: u64, asset: Asset, minor: i128) -> IdentifiedPosting<Account, Asset> {
    IdentifiedPosting {
        account: Account(account),
        asset,
        minor,
    }
}

#[test]
fn entity_scoped_idempotency_and_balances() {
    let mut book = Book::default();
    let a = [posting(1, Asset::Usd, 50), posting(2, Asset::Usd, -50)];
    let b = [posting(1, Asset::Usd, 70), posting(2, Asset::Usd, -70)];
    assert_eq!(book.post(Entity(1), Operation(1), &a), Ok(()));
    assert_eq!(book.post(Entity(1), Operation(1), &a), Ok(()));
    assert_eq!(
        book.post(Entity(1), Operation(1), &b),
        Err(Error::IdConflict)
    );
    assert_eq!(book.post(Entity(2), Operation(1), &b), Ok(()));
    assert_eq!(book.balance(Entity(1), Account(1), Asset::Usd), 50);
    assert_eq!(book.balance(Entity(2), Account(1), Asset::Usd), 70);
    assert_eq!(book.balance(Entity(1), Account(2), Asset::Usd), -50);
    assert_eq!(book.balance(Entity(2), Account(2), Asset::Usd), -70);
}

#[test]
fn network_and_entity_partition_rejects_unbalanced_postings() {
    let mut book = Book::default();
    let mixed = [
        posting(1, Asset::BitcoinMainnet, 5),
        posting(2, Asset::BitcoinSignet, -5),
    ];
    assert_eq!(
        book.post(Entity(1), Operation(1), &mixed),
        Err(Error::Unbalanced)
    );
    assert_eq!(
        book.balance(Entity(1), Account(1), Asset::BitcoinMainnet),
        0
    );
    let valid = [
        posting(1, Asset::BitcoinMainnet, 5),
        posting(2, Asset::BitcoinMainnet, -5),
        posting(1, Asset::BitcoinSignet, 7),
        posting(2, Asset::BitcoinSignet, -7),
    ];
    assert_eq!(book.post(Entity(1), Operation(1), &valid), Ok(()));
    assert_eq!(
        book.balance(Entity(1), Account(1), Asset::BitcoinMainnet),
        5
    );
    assert_eq!(book.balance(Entity(1), Account(1), Asset::BitcoinSignet), 7);
    assert_eq!(
        book.balance(Entity(2), Account(1), Asset::BitcoinMainnet),
        0
    );
}

#[test]
fn legacy_consumer_still_compiles() {
    let mut book = Ledger::default();
    let p: Posting = Posting {
        account: 1,
        asset: 1,
        minor: 1,
    };
    assert_eq!(book.post(1, &[p]), Err(Error::Invalid));
}
