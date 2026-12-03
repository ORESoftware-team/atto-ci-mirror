use ah_platform_conformance::ledger::{Error, Ledger, Posting};

fn posting(account: u64, asset: u32, minor: i128) -> Posting {
    Posting {
        account,
        asset,
        minor,
    }
}

fn transfer(from: usize, to: usize, asset: usize, amount: i128) -> [Posting; 2] {
    [
        posting(from as u64 + 1, asset as u32 + 1, -amount),
        posting(to as u64 + 1, asset as u32 + 1, amount),
    ]
}

fn assert_book(book: &Ledger, expected: &[[i128; 2]; 3]) {
    for (account, balances) in expected.iter().enumerate() {
        for (asset, amount) in balances.iter().enumerate() {
            assert_eq!(book.balance(account as u64 + 1, asset as u32 + 1), *amount);
        }
    }
    for asset in 0..2 {
        assert_eq!(expected.iter().map(|row| row[asset]).sum::<i128>(), 0);
    }
}

#[test]
fn bounded_two_operation_histories_match_independent_balance_oracle() {
    let mut operations = Vec::new();
    for from in 0..3 {
        for to in 0..3 {
            if from != to {
                for asset in 0..2 {
                    for amount in [1_i128, 3, 5] {
                        operations.push((from, to, asset, amount));
                    }
                }
            }
        }
    }
    assert_eq!(operations.len(), 36);
    let mut histories = 0;
    for first in &operations {
        for second in &operations {
            let mut book = Ledger::default();
            let mut expected = [[0_i128; 2]; 3];
            for (id, &(from, to, asset, amount)) in [(1, first), (2, second)] {
                let entries = transfer(from, to, asset, amount);
                assert_eq!(book.post(id, &entries), Ok(()));
                expected[from][asset] -= amount;
                expected[to][asset] += amount;
                assert_book(&book, &expected);

                assert_eq!(book.post(id, &entries), Ok(()));
                assert_book(&book, &expected);
                let conflict = transfer(from, to, asset, amount + 1);
                assert_eq!(book.post(id, &conflict), Err(Error::IdConflict));
                assert_book(&book, &expected);
            }
            histories += 1;
        }
    }
    assert_eq!(histories, 1296);
}

#[test]
fn failed_posting_does_not_publish_partial_balances_or_reserve_id() {
    let mut book = Ledger::default();
    let initial = [posting(1, 1, i128::MAX), posting(2, 1, -i128::MAX)];
    assert_eq!(book.post(1, &initial), Ok(()));

    let rejected = [
        posting(3, 2, 1),
        posting(2, 2, -1),
        posting(1, 1, 1),
        posting(2, 1, -1),
    ];
    assert_eq!(book.post(2, &rejected), Err(Error::Overflow));
    assert_eq!(book.balance(1, 1), i128::MAX);
    assert_eq!(book.balance(2, 1), -i128::MAX);
    assert_eq!(book.balance(3, 2), 0);
    assert_eq!(book.balance(2, 2), 0);

    let cross_asset = [posting(3, 1, 1), posting(3, 2, -1)];
    assert_eq!(book.post(2, &cross_asset), Err(Error::Unbalanced));
    assert_eq!(book.balance(3, 1), 0);
    assert_eq!(book.balance(3, 2), 0);

    let accepted = [posting(3, 2, 1), posting(2, 2, -1)];
    assert_eq!(book.post(2, &accepted), Ok(()));
    assert_eq!(book.post(2, &accepted), Ok(()));
    assert_eq!(book.balance(3, 2), 1);
    assert_eq!(book.balance(2, 2), -1);
    assert_eq!(book.balance(1, 1), i128::MAX);
    assert_eq!(book.balance(2, 1), -i128::MAX);
}

#[test]
fn ordered_posting_identity_is_not_a_multiset() {
    let mut book = Ledger::default();
    let original = [posting(1, 1, -5), posting(2, 1, 5)];
    let reordered = [original[1].clone(), original[0].clone()];
    assert_eq!(book.post(1, &original), Ok(()));
    assert_eq!(book.post(1, &reordered), Err(Error::IdConflict));
    assert_eq!(book.balance(1, 1), -5);
    assert_eq!(book.balance(2, 1), 5);
    assert_eq!(book.post(1, &original), Ok(()));
    assert_eq!(book.balance(1, 1), -5);
    assert_eq!(book.balance(2, 1), 5);
}
