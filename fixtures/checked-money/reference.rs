fn main() {
    let values = [i64::MIN, -1_000_000, -250, -1, 0, 1, 250, 1_000_000, i64::MAX];
    let mut accepted = 0;
    let mut overflow = 0;
    for a in values {
        for b in values {
            for (op, result) in [(0, a.checked_add(b)), (1, a.checked_sub(b)), (2, a.checked_mul(b))] {
                match result {
                    Some(value) => {
                        println!("{op} {a} {b} {value}");
                        accepted += 1;
                    }
                    None => overflow += 1,
                }
            }
        }
    }
    assert_eq!(accepted + overflow, 243);
    eprintln!("oracle accepted={accepted} excluded_overflow={overflow}");
}
