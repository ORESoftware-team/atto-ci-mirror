//! Uses a fresh disposable PostgreSQL database. No real funds.
use std::{process::Command, thread};

fn query(sql: &str) -> String {
    let output = Command::new("psql")
        .args(["-X", "-Atq", "-v", "ON_ERROR_STOP=1", "-c", sql])
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8(output.stdout).unwrap().trim().to_owned()
}

#[test]
#[ignore = "requires disposable PostgreSQL database; CI explicitly executes"]
fn durable_postings_preserve_order_conservation_and_atomicity() {
    assert_eq!(std::env::var("PGDATABASE").as_deref(), Ok("ah_ledger_test"));
    let migration = Command::new("psql")
        .args([
            "-X",
            "-q",
            "-v",
            "ON_ERROR_STOP=1",
            "-f",
            "migrations/0001_ledger.sql",
        ])
        .output()
        .unwrap();
    assert!(
        migration.status.success(),
        "{}",
        String::from_utf8_lossy(&migration.stderr)
    );
    query("INSERT INTO ah_ledger.books VALUES (1),(2),(3)");
    let initial = "SELECT ah_ledger.post(1,1,ARRAY[1,2]::bigint[],ARRAY[1,1]::bigint[],ARRAY[170141183460469231731687303715884105727,-170141183460469231731687303715884105727]::numeric[])";
    assert_eq!(query(initial), "new");
    assert_eq!(query(initial), "replay");
    assert_eq!(
        query(
            "SELECT ah_ledger.post(1,1,ARRAY[2,1]::bigint[],ARRAY[1,1]::bigint[],ARRAY[-170141183460469231731687303715884105727,170141183460469231731687303715884105727]::numeric[])"
        ),
        "conflict"
    );
    assert_eq!(
        query(
            "SELECT ah_ledger.post(1,2,ARRAY[3,2,1,2]::bigint[],ARRAY[2,2,1,1]::bigint[],ARRAY[1,-1,1,-1]::numeric[])"
        ),
        "overflow"
    );
    assert_eq!(
        query("SELECT count(*) FROM ah_ledger.balances WHERE entity=1 AND asset=2"),
        "0"
    );
    assert_eq!(
        query(
            "SELECT ah_ledger.post(1,2,ARRAY[3,2]::bigint[],ARRAY[1,2]::bigint[],ARRAY[1,-1]::numeric[])"
        ),
        "unbalanced"
    );
    assert_eq!(
        query("SELECT count(*) FROM ah_ledger.journal WHERE entity=1"),
        "1"
    );
    assert_eq!(
        query(
            "SELECT ah_ledger.post(1,2,ARRAY[3,2]::bigint[],ARRAY[2,2]::bigint[],ARRAY[1,-1]::numeric[])"
        ),
        "new"
    );
    assert_eq!(
        query(
            "SELECT ah_ledger.post(1,3,ARRAY[1,2]::bigint[],ARRAY[2,2]::bigint[],ARRAY[0.5,-0.5]::numeric[])"
        ),
        "invalid"
    );
    assert_eq!(
        query(
            "SELECT ah_ledger.post(2,1,ARRAY[1,2]::bigint[],ARRAY[1,1]::bigint[],ARRAY[5,-5]::numeric[])"
        ),
        "new"
    );
    assert_eq!(
        query("SELECT minor FROM ah_ledger.balances WHERE entity=2 AND account=1 AND asset=1"),
        "5"
    );

    // Competing writes reuse one operation ID but disagree on content.
    let a = thread::spawn(|| {
        query(
            "SELECT ah_ledger.post(3,1,ARRAY[1,2]::bigint[],ARRAY[1,1]::bigint[],ARRAY[5,-5]::numeric[])",
        )
    });
    let b = thread::spawn(|| {
        query(
            "SELECT ah_ledger.post(3,1,ARRAY[1,2]::bigint[],ARRAY[1,1]::bigint[],ARRAY[7,-7]::numeric[])",
        )
    });
    let mut results = [a.join().unwrap(), b.join().unwrap()];
    results.sort();
    assert_eq!(results, ["conflict", "new"]);
    assert_eq!(
        query("SELECT count(*) FROM ah_ledger.journal WHERE entity=3"),
        "1"
    );
    assert_eq!(
        query(
            "SELECT count(*) FROM (SELECT entity,asset FROM ah_ledger.balances GROUP BY entity,asset HAVING sum(minor) <> 0) AS broken"
        ),
        "0"
    );

    // A transaction that has staged both journal and balances rolls back together.
    assert_eq!(
        query(
            "BEGIN; SELECT ah_ledger.post(2,2,ARRAY[1,2]::bigint[],ARRAY[1,1]::bigint[],ARRAY[9,-9]::numeric[]); ROLLBACK;"
        ),
        "new"
    );
    assert_eq!(
        query("SELECT count(*) FROM ah_ledger.journal WHERE entity=2"),
        "1"
    );
    assert_eq!(
        query("SELECT minor FROM ah_ledger.balances WHERE entity=2 AND account=1 AND asset=1"),
        "5"
    );
}
