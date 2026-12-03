// Independent bounded reference arithmetic, not a ledger implementation.
fn main() {
    let opening = 1000_i64;
    let amount = 250_i64;
    let debit = opening.checked_sub(amount).unwrap();
    let credit = 0_i64.checked_add(amount).unwrap();
    println!("debit {}", debit);
    println!("credit {}", credit);
    println!("conservation {}", debit.checked_add(credit).unwrap());
    println!("signed_delta {}", amount.checked_sub(opening).unwrap());
}
