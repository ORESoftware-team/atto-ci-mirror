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
    differential_history();
    durable_reversals();
    funded_exchanges();
    pool_swaps();
    durable_liquidity();
    reserved_pool_writes();
    scoped_pool_clients();
}

fn differential_history() {
    use ah_ledger::{EntityLedger, Error, Posting};
    use std::collections::BTreeSet;

    let mut reference = EntityLedger::<u64, u64, u32, u64>::default();
    let mut committed = BTreeSet::new();
    query("INSERT INTO ah_ledger.books VALUES (4),(5)");
    let mut comparisons = 0;
    for entity in [4_u64, 5] {
        for asset in [1_u32, 2] {
            let id = u64::from(asset) * 10;
            let cases = [
                (id, 10_i128, asset, asset),
                (id, 10, asset, asset),
                (id, 11, asset, asset),
                (id + 1, 4, asset, 3),
                (id + 1, 4, asset, asset),
                (id + 2, 0, asset, asset),
                (id + 2, -3, asset, asset),
            ];
            for (operation, amount, left, right) in cases {
                let entries = [
                    Posting {
                        account: 1,
                        asset: left,
                        minor: amount,
                    },
                    Posting {
                        account: 2,
                        asset: right,
                        minor: -amount,
                    },
                ];
                let expected = match reference.post(entity, operation, &entries) {
                    Ok(()) if committed.insert((entity, operation)) => "new",
                    Ok(()) => "replay",
                    Err(Error::Invalid) => "invalid",
                    Err(Error::Unbalanced) => "unbalanced",
                    Err(Error::Overflow) => "overflow",
                    Err(Error::IdConflict) => "conflict",
                };
                let actual = query(&format!(
                    "SELECT ah_ledger.post({entity},{operation},ARRAY[1,2]::bigint[],ARRAY[{left},{right}]::bigint[],ARRAY[{amount},{}]::numeric[])",
                    -amount
                ));
                assert_eq!(actual, expected, "entity={entity}, op={operation}");
                let actual_state = query(
                    "SELECT e.entity,a.account,c.asset,COALESCE(b.minor,0) FROM (VALUES (4),(5)) e(entity) CROSS JOIN (VALUES (1),(2)) a(account) CROSS JOIN (VALUES (1),(2),(3)) c(asset) LEFT JOIN ah_ledger.balances b ON (b.entity,b.account,b.asset)=(e.entity,a.account,c.asset) ORDER BY e.entity,a.account,c.asset",
                );
                let mut expected_state = Vec::new();
                for e in [4, 5] {
                    for a in [1, 2] {
                        for c in [1, 2, 3] {
                            expected_state
                                .push(format!("{e}|{a}|{c}|{}", reference.balance(e, a, c)));
                        }
                    }
                }
                assert_eq!(actual_state, expected_state.join("\n"));
                assert_eq!(
                    query("SELECT count(*) FROM ah_ledger.journal WHERE entity IN (4,5)"),
                    committed.len().to_string()
                );
                comparisons += 1;
            }
        }
    }
    assert_eq!(comparisons, 28);
    assert_eq!(committed.len(), 12);
    println!("PASS 28 Rust/PostgreSQL decisions, 336 balance comparisons, 28 journal counts");
}

fn durable_reversals() {
    let migration = Command::new("psql")
        .args([
            "-X",
            "-q",
            "-v",
            "ON_ERROR_STOP=1",
            "-f",
            "migrations/0002_linked_reversals.sql",
        ])
        .output()
        .unwrap();
    assert!(
        migration.status.success(),
        "{}",
        String::from_utf8_lossy(&migration.stderr)
    );
    query("INSERT INTO ah_ledger.books VALUES (6),(7),(8)");
    for entity in [6, 7] {
        assert_eq!(
            query(&format!(
                "SELECT ah_ledger.post({entity},1,ARRAY[1,2]::bigint[],ARRAY[1,1]::bigint[],ARRAY[50,-50]::numeric[])"
            )),
            "new"
        );
    }
    assert_eq!(query("SELECT ah_ledger.reverse(8,1,2)"), "unknown_original");
    assert_eq!(query("SELECT ah_ledger.reverse(6,1,1)"), "conflict");
    assert_eq!(
        query("BEGIN; SELECT ah_ledger.reverse(6,1,2); ROLLBACK;"),
        "new"
    );
    assert_eq!(query("SELECT count(*) FROM ah_ledger.reversals"), "0");
    assert_eq!(
        query("SELECT minor FROM ah_ledger.balances WHERE entity=6 AND account=1 AND asset=1"),
        "50"
    );
    let a = thread::spawn(|| query("SELECT ah_ledger.reverse(6,1,2)"));
    let b = thread::spawn(|| query("SELECT ah_ledger.reverse(6,1,3)"));
    let mut outcomes = [a.join().unwrap(), b.join().unwrap()];
    outcomes.sort();
    assert_eq!(outcomes, ["already_reversed", "new"]);
    let winner = query("SELECT reversal FROM ah_ledger.reversals WHERE entity=6 AND original=1");
    assert_eq!(
        query(&format!("SELECT ah_ledger.reverse(6,1,{winner})")),
        "replay"
    );
    assert_eq!(
        query(&format!("SELECT ah_ledger.reverse(6,{winner},4)")),
        "reversal_of_reversal"
    );
    assert_eq!(
        query("SELECT count(*) FROM ah_ledger.journal WHERE entity=6"),
        "2"
    );
    assert_eq!(
        query("SELECT count(*) FROM ah_ledger.balances WHERE entity=6 AND minor<>0"),
        "0"
    );
    assert_eq!(
        query("SELECT minor FROM ah_ledger.balances WHERE entity=7 AND account=1 AND asset=1"),
        "50"
    );
    assert_eq!(
        query(
            "SELECT ah_ledger.post(8,1,ARRAY[1,2,3]::bigint[],ARRAY[1,1,1]::bigint[],ARRAY[-170141183460469231731687303715884105728,170141183460469231731687303715884105727,1]::numeric[])"
        ),
        "new"
    );
    assert_eq!(query("SELECT ah_ledger.reverse(8,1,2)"), "overflow");
    assert_eq!(
        query("SELECT count(*) FROM ah_ledger.journal WHERE entity=8"),
        "1"
    );
    assert_eq!(query("SELECT count(*) FROM ah_ledger.reversals"), "1");
    println!(
        "PASS linked compensation, competing reversals, replay, isolation, rollback and overflow"
    );
}

fn funded_exchanges() {
    let migration = Command::new("psql")
        .args([
            "-X",
            "-q",
            "-v",
            "ON_ERROR_STOP=1",
            "-f",
            "migrations/0003_funded_exchange.sql",
        ])
        .output()
        .unwrap();
    assert!(
        migration.status.success(),
        "{}",
        String::from_utf8_lossy(&migration.stderr)
    );
    query("INSERT INTO ah_ledger.books VALUES (9),(10)");
    for entity in [9, 10] {
        assert_eq!(
            query(&format!(
                "SELECT ah_ledger.post({entity},1,ARRAY[1,3,2,3]::bigint[],ARRAY[1,1,2,2]::bigint[],ARRAY[100,-100,100,-100]::numeric[])"
            )),
            "new"
        );
    }
    let first = "SELECT ah_ledger.exchange(9,2,1,2,1,2,60,70)";
    assert_eq!(
        query("SELECT ah_ledger.exchange(9,2,1,2,1,1,60,70)"),
        "invalid"
    );
    assert_eq!(query(&format!("BEGIN; {first}; ROLLBACK;")), "new");
    assert_eq!(query("SELECT count(*) FROM ah_ledger.exchanges"), "0");
    let a = thread::spawn(|| query(first));
    let b = thread::spawn(|| query("SELECT ah_ledger.exchange(9,3,1,2,1,2,60,70)"));
    let mut outcomes = [a.join().unwrap(), b.join().unwrap()];
    outcomes.sort();
    assert_eq!(outcomes, ["insufficient_funds", "new"]);
    let winner = query("SELECT operation FROM ah_ledger.exchanges WHERE entity=9");
    assert_eq!(
        query(&format!(
            "SELECT ah_ledger.exchange(9,{winner},1,2,1,2,60,70)"
        )),
        "replay"
    );
    assert_eq!(
        query(&format!(
            "SELECT ah_ledger.exchange(9,{winner},1,2,1,2,61,70)"
        )),
        "conflict"
    );
    assert_eq!(
        query("SELECT minor FROM ah_ledger.balances WHERE entity=9 AND account=1 AND asset=1"),
        "40"
    );
    assert_eq!(
        query("SELECT minor FROM ah_ledger.balances WHERE entity=9 AND account=2 AND asset=2"),
        "30"
    );
    assert_eq!(
        query("SELECT minor FROM ah_ledger.balances WHERE entity=9 AND account=1 AND asset=2"),
        "70"
    );
    assert_eq!(
        query("SELECT minor FROM ah_ledger.balances WHERE entity=9 AND account=2 AND asset=1"),
        "60"
    );
    assert_eq!(
        query("SELECT minor FROM ah_ledger.balances WHERE entity=10 AND account=1 AND asset=1"),
        "100"
    );
    assert_eq!(
        query("SELECT count(*) FROM ah_ledger.journal WHERE entity=9"),
        "2"
    );
    assert_eq!(
        query(
            "SELECT count(*) FROM (SELECT entity,asset FROM ah_ledger.balances GROUP BY entity,asset HAVING sum(minor) <> 0) broken"
        ),
        "0"
    );
    // A generic posting cannot acquire an exchange receipt by reusing its ID.
    assert_eq!(
        query(
            "SELECT ah_ledger.post(10,2,ARRAY[1,2,2,1]::bigint[],ARRAY[1,1,2,2]::bigint[],ARRAY[-1,1,-1,1]::numeric[])"
        ),
        "new"
    );
    assert_eq!(
        query("SELECT ah_ledger.exchange(10,2,1,2,1,2,1,1)"),
        "conflict"
    );
    println!(
        "PASS funded exchange concurrent spend, exact replay, conflict, rollback, isolation and conservation"
    );
}

fn pool_swaps() {
    let migration = Command::new("psql")
        .args([
            "-X",
            "-q",
            "-v",
            "ON_ERROR_STOP=1",
            "-f",
            "migrations/0004_pool_swaps.sql",
        ])
        .output()
        .unwrap();
    assert!(
        migration.status.success(),
        "{}",
        String::from_utf8_lossy(&migration.stderr)
    );
    query("INSERT INTO ah_ledger.books VALUES (11),(12)");
    for entity in [11, 12] {
        assert_eq!(
            query(&format!(
                "SELECT ah_ledger.post({entity},1,ARRAY[1,3,2,3,2,3]::bigint[],ARRAY[1,1,1,1,2,2]::bigint[],ARRAY[100,-100,1000,-1000,2000,-2000]::numeric[])"
            )),
            "new"
        );
        query(&format!(
            "INSERT INTO ah_ledger.pools(entity,account,asset_a,asset_b,fee_bps) VALUES ({entity},2,1,2,30)"
        ));
    }
    let swap = "SELECT ah_ledger.pool_swap(11,2,2,1,0,1,100,180,1000,2000)";
    assert_eq!(
        query("SELECT ah_ledger.pool_swap(11,2,2,1,0,1,100,181,1000,2000)"),
        "limit"
    );
    assert_eq!(
        query("SELECT ah_ledger.pool_swap(11,2,2,1,0,1,100,180,1001,2000)"),
        "stale"
    );
    assert_eq!(query(&format!("BEGIN; {swap}; ROLLBACK;")), "new");
    assert_eq!(query("SELECT count(*) FROM ah_ledger.pool_swaps"), "0");
    let a = thread::spawn(|| query(swap));
    let b = thread::spawn(|| query("SELECT ah_ledger.pool_swap(11,3,2,1,0,1,100,180,1000,2000)"));
    let mut outcomes = [a.join().unwrap(), b.join().unwrap()];
    outcomes.sort();
    assert_eq!(outcomes, ["new", "stale"]);
    let winner = query("SELECT operation FROM ah_ledger.pool_swaps WHERE entity=11");
    assert_eq!(
        query(&format!(
            "SELECT ah_ledger.pool_swap(11,{winner},2,1,0,1,100,180,1000,2000)"
        )),
        "replay"
    );
    assert_eq!(
        query(&format!(
            "SELECT ah_ledger.pool_swap(11,{winner},2,1,0,1,100,179,1000,2000)"
        )),
        "conflict"
    );
    assert_eq!(
        query("SELECT amount_out FROM ah_ledger.pool_swaps WHERE entity=11"),
        "180"
    );
    assert_eq!(
        query("SELECT version FROM ah_ledger.pools WHERE entity=11"),
        "1"
    );
    assert_eq!(
        query("SELECT minor FROM ah_ledger.balances WHERE entity=11 AND account=2 AND asset=1"),
        "1100"
    );
    assert_eq!(
        query("SELECT minor FROM ah_ledger.balances WHERE entity=11 AND account=2 AND asset=2"),
        "1820"
    );
    assert_eq!(
        query("SELECT version FROM ah_ledger.pools WHERE entity=12"),
        "0"
    );
    assert_eq!(
        query("SELECT ah_ledger.pool_swap(11,4,2,1,1,2,100,0,1820,1100)"),
        "new"
    );
    assert_eq!(
        query("SELECT amount_out FROM ah_ledger.pool_swaps WHERE entity=11 AND operation=4"),
        "56"
    );
    assert_eq!(
        query(
            "SELECT count(*) FROM (SELECT entity,asset FROM ah_ledger.balances GROUP BY entity,asset HAVING sum(minor) <> 0) broken"
        ),
        "0"
    );
    println!(
        "PASS ledger-backed AMM: exact quotient, snapshot fence, competing swap, rollback, replay and per-asset conservation"
    );
}

fn durable_liquidity() {
    let migration = Command::new("psql")
        .args([
            "-X",
            "-q",
            "-v",
            "ON_ERROR_STOP=1",
            "-f",
            "migrations/0005_liquidity.sql",
        ])
        .output()
        .unwrap();
    assert!(
        migration.status.success(),
        "{}",
        String::from_utf8_lossy(&migration.stderr)
    );
    query("INSERT INTO ah_ledger.books VALUES (13),(14)");
    for e in [13, 14] {
        assert_eq!(
            query(&format!(
                "SELECT ah_ledger.post({e},1,ARRAY[1,3,1,3,2,3,2,3]::bigint[],ARRAY[1,1,2,2,1,1,2,2]::bigint[],ARRAY[100,-100,200,-200,1000,-1000,2000,-2000]::numeric[])"
            )),
            "new"
        );
        query(&format!(
            "INSERT INTO ah_ledger.pools(entity,account,asset_a,asset_b,fee_bps) VALUES ({e},2,1,2,30)"
        ));
        assert_eq!(
            query(&format!("SELECT ah_ledger.seed_shares({e},2,4,1000)")),
            "new"
        );
        assert_eq!(
            query(&format!("SELECT ah_ledger.seed_shares({e},2,4,1000)")),
            "conflict"
        );
    }
    let mint = "SELECT ah_ledger.liquidity(13,2,2,1,true,100,0,100,200,1000,2000,1000)";
    assert_eq!(
        query("SELECT ah_ledger.liquidity(13,2,2,1,true,100,0,99,200,1000,2000,1000)"),
        "limit"
    );
    assert_eq!(query(&format!("BEGIN; {mint}; ROLLBACK;")), "new");
    assert_eq!(
        query("SELECT count(*) FROM ah_ledger.liquidity_receipts"),
        "0"
    );
    let a = thread::spawn(|| query(mint));
    let b = thread::spawn(|| {
        query("SELECT ah_ledger.liquidity(13,3,2,1,true,100,0,100,200,1000,2000,1000)")
    });
    let mut results = [a.join().unwrap(), b.join().unwrap()];
    results.sort();
    assert_eq!(results, ["new", "stale"]);
    let winner = query("SELECT operation FROM ah_ledger.liquidity_receipts WHERE entity=13");
    assert_eq!(
        query(&format!(
            "SELECT ah_ledger.liquidity(13,{winner},2,1,true,100,0,100,200,1000,2000,1000)"
        )),
        "replay"
    );
    assert_eq!(
        query(&format!(
            "SELECT ah_ledger.liquidity(13,{winner},2,1,true,100,0,101,200,1000,2000,1000)"
        )),
        "conflict"
    );
    assert_eq!(
        query("SELECT ah_ledger.liquidity(13,4,2,1,false,101,1,0,0,1100,2200,1100)"),
        "insufficient_shares"
    );
    assert_eq!(
        query("SELECT ah_ledger.liquidity(13,4,2,1,false,100,1,101,200,1100,2200,1100)"),
        "limit"
    );
    assert_eq!(
        query("SELECT ah_ledger.liquidity(13,4,2,1,false,100,1,100,200,1100,2200,1100)"),
        "new"
    );
    assert_eq!(
        query("SELECT count(*) FROM ah_ledger.pool_share_owners WHERE entity=13 AND owner=1"),
        "0"
    );
    assert_eq!(
        query("SELECT supply FROM ah_ledger.pool_share_supply WHERE entity=13"),
        "1000"
    );
    assert_eq!(
        query("SELECT sum(shares) FROM ah_ledger.pool_share_owners WHERE entity=13"),
        "1000"
    );
    assert_eq!(
        query("SELECT version FROM ah_ledger.pools WHERE entity=13"),
        "2"
    );
    assert_eq!(
        query("SELECT version FROM ah_ledger.pools WHERE entity=14"),
        "0"
    );
    assert_eq!(
        query("SELECT minor FROM ah_ledger.balances WHERE entity=13 AND account=1 AND asset=1"),
        "100"
    );
    assert_eq!(
        query("SELECT minor FROM ah_ledger.balances WHERE entity=13 AND account=2 AND asset=2"),
        "2000"
    );
    assert_eq!(
        query(
            "SELECT count(*) FROM (SELECT entity,asset FROM ah_ledger.balances GROUP BY entity,asset HAVING sum(minor)<>0) broken"
        ),
        "0"
    );
    println!(
        "PASS durable liquidity: owner bounds, exact replay, concurrent mint, rollback and share conservation"
    );
}

fn reserved_pool_writes() {
    let migration = Command::new("psql")
        .args([
            "-X",
            "-q",
            "-v",
            "ON_ERROR_STOP=1",
            "-f",
            "migrations/0006_reserved_pool.sql",
        ])
        .output()
        .unwrap();
    assert!(
        migration.status.success(),
        "{}",
        String::from_utf8_lossy(&migration.stderr)
    );
    assert_eq!(
        query(
            "SELECT ah_ledger.post(13,20,ARRAY[2,1]::bigint[],ARRAY[1,1]::bigint[],ARRAY[-1,1]::numeric[])"
        ),
        "reserved_pool"
    );
    assert_eq!(
        query("SELECT ah_ledger.exchange(13,20,1,2,1,2,1,1)"),
        "reserved_pool"
    );
    assert_eq!(query("SELECT ah_ledger.reverse(13,4,20)"), "reserved_pool");
    assert_eq!(query("SELECT ah_ledger.reverse(13,1,20)"), "reserved_pool");
    assert_eq!(
        query("SELECT count(*) FROM ah_ledger.journal WHERE entity=13 AND operation=20"),
        "0"
    );
    assert_eq!(
        query("SELECT ah_ledger.liquidity(13,20,2,1,true,100,2,100,200,1000,2000,1000)"),
        "new"
    );
    assert_eq!(
        query("SELECT ah_ledger.pool_swap(13,21,2,1,3,1,1,0,1100,2200)"),
        "dust"
    );
    assert_eq!(
        query(
            "SELECT ah_ledger.post(13,21,ARRAY[1,3]::bigint[],ARRAY[1,1]::bigint[],ARRAY[10,-10]::numeric[])"
        ),
        "new"
    );
    assert_eq!(
        query("SELECT ah_ledger.pool_swap(13,22,2,1,3,1,10,0,1100,2200)"),
        "new"
    );
    assert_eq!(query("SELECT ah_ledger.reverse(13,22,23)"), "reserved_pool");
    assert_eq!(query("SELECT ah_ledger.reverse(13,21,23)"), "new");
    assert_eq!(
        query("SELECT version FROM ah_ledger.pools WHERE entity=13"),
        "4"
    );
    assert_eq!(
        query("SELECT supply FROM ah_ledger.pool_share_supply WHERE entity=13"),
        "1100"
    );
    assert_eq!(
        query("SELECT sum(shares) FROM ah_ledger.pool_share_owners WHERE entity=13"),
        "1100"
    );
    assert_eq!(
        query(
            "SELECT count(*) FROM (SELECT entity,asset FROM ah_ledger.balances GROUP BY entity,asset HAVING sum(minor)<>0) broken"
        ),
        "0"
    );
    println!(
        "PASS reserved pool: generic posting, exchange and reversal denied; pool-aware and ordinary operations preserved"
    );
}

fn scoped_pool_clients() {
    let migration = Command::new("psql")
        .args([
            "-X",
            "-q",
            "-v",
            "ON_ERROR_STOP=1",
            "-f",
            "migrations/0007_pool_capabilities.sql",
        ])
        .output()
        .unwrap();
    assert!(
        migration.status.success(),
        "{}",
        String::from_utf8_lossy(&migration.stderr)
    );
    query(
        "CREATE ROLE ah_synthetic_alice NOLOGIN; CREATE ROLE ah_synthetic_bob NOLOGIN; GRANT ah_pool_client TO ah_synthetic_alice,ah_synthetic_bob",
    );
    query("INSERT INTO ah_ledger.pool_capabilities VALUES ('ah_synthetic_alice',14,2,1)");
    let mint = "SELECT ah_ledger.client_liquidity(14,30,2,1,true,100,0,100,200,1000,2000,1000)";
    assert_eq!(
        query(&format!(
            "SET SESSION AUTHORIZATION ah_synthetic_bob; {mint}; RESET SESSION AUTHORIZATION"
        )),
        "denied"
    );
    assert_eq!(
        query(
            "SET SESSION AUTHORIZATION ah_synthetic_alice; SELECT ah_ledger.client_liquidity(13,30,2,1,true,100,0,100,200,1000,2000,1000); RESET SESSION AUTHORIZATION"
        ),
        "denied"
    );
    assert_eq!(
        query(
            "SET SESSION AUTHORIZATION ah_synthetic_alice; SELECT ah_ledger.client_liquidity(14,30,2,4,false,1,0,0,0,1000,2000,1000); RESET SESSION AUTHORIZATION"
        ),
        "denied"
    );
    assert_eq!(
        query(&format!(
            "SET SESSION AUTHORIZATION ah_synthetic_alice; {mint}; RESET SESSION AUTHORIZATION"
        )),
        "new"
    );
    assert_eq!(
        query(&format!(
            "SET SESSION AUTHORIZATION ah_synthetic_alice; {mint}; RESET SESSION AUTHORIZATION"
        )),
        "replay"
    );
    query(
        "SET SESSION AUTHORIZATION ah_synthetic_alice; DO $probe$ BEGIN BEGIN PERFORM ah_ledger.post_internal(14,31,ARRAY[2,1]::bigint[],ARRAY[1,1]::bigint[],ARRAY[-1,1]::numeric[]); RAISE EXCEPTION 'internal call allowed'; EXCEPTION WHEN insufficient_privilege THEN NULL; END; BEGIN UPDATE ah_ledger.pool_share_supply SET supply=1; RAISE EXCEPTION 'table write allowed'; EXCEPTION WHEN insufficient_privilege THEN NULL; END; END $probe$; RESET SESSION AUTHORIZATION",
    );
    query("DELETE FROM ah_ledger.pool_capabilities WHERE login_name='ah_synthetic_alice'");
    assert_eq!(
        query(&format!(
            "SET SESSION AUTHORIZATION ah_synthetic_alice; {mint}; RESET SESSION AUTHORIZATION"
        )),
        "denied"
    );
    assert_eq!(
        query("SELECT supply FROM ah_ledger.pool_share_supply WHERE entity=14"),
        "1100"
    );
    println!(
        "PASS scoped pool client: authenticated login binding, cross-account/entity denial, internal/table denial, replay and revocation"
    );
}
