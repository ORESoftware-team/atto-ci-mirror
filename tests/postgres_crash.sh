#!/usr/bin/env bash
# Only the disposable GitHub Actions service is eligible for destructive testing.
set -euo pipefail
: "${TEST_POSTGRES_CONTAINER:?}"
[[ "${GITHUB_ACTIONS:-}" == true && "$PGDATABASE" == ah_ledger_test && "$PGHOST" == 127.0.0.1 ]]
[[ "$TEST_POSTGRES_CONTAINER" =~ ^[a-f0-9]{64}$ ]]
test "$(docker inspect --format '{{.Config.Image}}' "$TEST_POSTGRES_CONTAINER")" = postgres:16
query() { psql -X -Atq -v ON_ERROR_STOP=1 -c "$1"; }
expect() { local actual; actual=$(query "$1"); test "$actual" = "$2" || { printf 'expected %s got %s\n' "$2" "$actual"; exit 1; }; }
# Entity 14 contains one previously committed mint from the scoped client test.
mint="SELECT ah_ledger.liquidity(14,30,2,1,true,100,0,100,200,1000,2000,1000)"
burn="SELECT ah_ledger.liquidity(14,31,2,1,false,100,1,100,200,1100,2200,1100)"
expect "$mint" replay
expect "SHOW fsync" on
expect "SHOW synchronous_commit" on
expect "SELECT supply FROM ah_ledger.pool_share_supply WHERE entity=14" 1100
PGAPPNAME=ah_crash_uncommitted psql -X -Atq -v ON_ERROR_STOP=1 -c "BEGIN; DO \$\$ BEGIN IF ah_ledger.liquidity(14,31,2,1,false,100,1,100,200,1100,2200,1100) <> 'new' THEN RAISE EXCEPTION 'burn was not staged'; END IF; END \$\$; SELECT pg_sleep(600); COMMIT;" > "$RUNNER_TEMP/ah-crash-client.log" 2>&1 &
client=$!
trap 'kill "$client" 2>/dev/null || true' EXIT
ready=0
for i in $(seq 1 30); do
    if [[ "$(query "SELECT count(*) FROM pg_stat_activity WHERE application_name='ah_crash_uncommitted' AND wait_event='PgSleep'")" == 1 ]]; then ready=1; break; fi
    sleep 1
done
test "$ready" = 1
docker kill --signal KILL "$TEST_POSTGRES_CONTAINER"
if wait "$client"; then echo 'unexpected successful interrupted transaction'; exit 1; fi
trap - EXIT
docker start "$TEST_POSTGRES_CONTAINER"
ready=0
for i in $(seq 1 60); do
    if query "SELECT 1" >/dev/null 2>&1; then ready=1; break; fi
    sleep 1
done
test "$ready" = 1
expect "SELECT count(*) FROM ah_ledger.journal WHERE entity=14 AND operation=31" 0
expect "SELECT count(*) FROM ah_ledger.liquidity_receipts WHERE entity=14 AND operation=31" 0
expect "SELECT supply FROM ah_ledger.pool_share_supply WHERE entity=14" 1100
expect "SELECT shares FROM ah_ledger.pool_share_owners WHERE entity=14 AND owner=1" 100
expect "SELECT version FROM ah_ledger.pools WHERE entity=14" 1
expect "SELECT minor FROM ah_ledger.balances WHERE entity=14 AND account=2 AND asset=1" 1100
expect "SELECT minor FROM ah_ledger.balances WHERE entity=14 AND account=2 AND asset=2" 2200
expect "$mint" replay
expect "$burn" new
expect "$burn" replay
expect "SELECT sum(shares) FROM ah_ledger.pool_share_owners WHERE entity=14" 1000
expect "SELECT supply FROM ah_ledger.pool_share_supply WHERE entity=14" 1000
expect "SELECT version FROM ah_ledger.pools WHERE entity=14" 2
expect "SELECT count(*) FROM (SELECT entity,asset FROM ah_ledger.balances GROUP BY entity,asset HAVING sum(minor)<>0) broken" 0
echo "PASS actual PostgreSQL SIGKILL/restart: committed mint survives, staged burn rolls back, exact retry converges"
