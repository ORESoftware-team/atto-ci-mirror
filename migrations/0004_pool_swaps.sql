-- Synthetic ledger-backed exact-input AMM; reserves are journal balances,
-- not a second mutable reserve store. Trusted database owner only.
-- No share issuance, external quote authentication, or live settlement.
BEGIN;
CREATE TABLE ah_ledger.pools (
    entity bigint NOT NULL REFERENCES ah_ledger.books(entity),
    account bigint NOT NULL CHECK (account > 0),
    asset_a bigint NOT NULL CHECK (asset_a BETWEEN 1 AND 4294967295),
    asset_b bigint NOT NULL CHECK (asset_b BETWEEN 1 AND 4294967295),
    fee_bps integer NOT NULL CHECK (fee_bps BETWEEN 0 AND 9999),
    version bigint NOT NULL DEFAULT 0 CHECK (version >= 0),
    PRIMARY KEY (entity, account),
    CHECK (asset_a <> asset_b)
);
CREATE TABLE ah_ledger.pool_swaps (
    entity bigint NOT NULL,
    operation bigint NOT NULL,
    pool bigint NOT NULL,
    trader bigint NOT NULL,
    expected_version bigint NOT NULL,
    asset_in bigint NOT NULL,
    amount_in ah_ledger.minor NOT NULL,
    min_out ah_ledger.minor NOT NULL,
    expected_x ah_ledger.minor NOT NULL,
    expected_y ah_ledger.minor NOT NULL,
    amount_out ah_ledger.minor NOT NULL,
    PRIMARY KEY (entity, operation),
    FOREIGN KEY (entity, operation) REFERENCES ah_ledger.exchanges(entity, operation),
    FOREIGN KEY (entity, pool) REFERENCES ah_ledger.pools(entity, account)
);
REVOKE ALL ON ah_ledger.pools, ah_ledger.pool_swaps FROM PUBLIC;

CREATE FUNCTION ah_ledger.pool_swap(
    e bigint, op bigint, p bigint, t bigint, ver bigint, asset bigint,
    qty numeric, minimum numeric, expected_x numeric, expected_y numeric
) RETURNS text LANGUAGE plpgsql AS $$
DECLARE
    cfg ah_ledger.pools%ROWTYPE;
    prior ah_ledger.pool_swaps%ROWTYPE;
    other bigint;
    x numeric;
    y numeric;
    effective numeric;
    output numeric;
    result text;
    mx constant numeric := 170141183460469231731687303715884105727;
BEGIN
    IF e IS NULL OR op IS NULL OR p IS NULL OR t IS NULL OR ver IS NULL
       OR asset IS NULL OR qty IS NULL OR minimum IS NULL
       OR expected_x IS NULL OR expected_y IS NULL
       OR e <= 0 OR op <= 0 OR p <= 0 OR t <= 0 OR p = t OR ver < 0
       OR qty NOT BETWEEN 1 AND mx OR minimum NOT BETWEEN 0 AND mx
       OR expected_x NOT BETWEEN 1 AND mx OR expected_y NOT BETWEEN 1 AND mx
       OR qty <> trunc(qty) OR minimum <> trunc(minimum)
       OR expected_x <> trunc(expected_x) OR expected_y <> trunc(expected_y) THEN
        RETURN 'invalid';
    END IF;
    PERFORM 1 FROM ah_ledger.books WHERE entity=e FOR UPDATE;
    IF NOT FOUND THEN RETURN 'unknown_book'; END IF;
    SELECT * INTO prior FROM ah_ledger.pool_swaps WHERE entity=e AND operation=op;
    IF FOUND THEN
        IF prior.pool=p AND prior.trader=t AND prior.expected_version=ver
           AND prior.asset_in=asset AND prior.amount_in=qty AND prior.min_out=minimum
           AND prior.expected_x=pool_swap.expected_x AND prior.expected_y=pool_swap.expected_y THEN
            RETURN 'replay';
        END IF;
        RETURN 'conflict';
    END IF;
    IF EXISTS (SELECT 1 FROM ah_ledger.journal WHERE entity=e AND operation=op) THEN
        RETURN 'conflict';
    END IF;
    SELECT * INTO cfg FROM ah_ledger.pools WHERE entity=e AND account=p;
    IF NOT FOUND THEN RETURN 'unknown_pool'; END IF;
    IF EXISTS (SELECT 1 FROM ah_ledger.pools WHERE entity=e AND account=t) THEN
        RETURN 'invalid';
    END IF;
    IF asset=cfg.asset_a THEN other := cfg.asset_b;
    ELSIF asset=cfg.asset_b THEN other := cfg.asset_a;
    ELSE RETURN 'invalid'; END IF;
    SELECT minor INTO x FROM ah_ledger.balances WHERE entity=e AND account=p AND ah_ledger.balances.asset=pool_swap.asset;
    SELECT minor INTO y FROM ah_ledger.balances WHERE entity=e AND account=p AND ah_ledger.balances.asset=other;
    IF cfg.version<>ver OR x IS DISTINCT FROM expected_x OR y IS DISTINCT FROM expected_y THEN
        RETURN 'stale';
    END IF;
    IF cfg.version=9223372036854775807 OR x+qty>mx THEN RETURN 'overflow'; END IF;
    -- PostgreSQL numeric div is exact integer quotient; no rounded decimal division.
    effective := div(qty*(10000-cfg.fee_bps),10000);
    output := div(y*effective,x+effective);
    IF output=0 THEN RETURN 'dust'; END IF;
    IF output<minimum THEN RETURN 'limit'; END IF;
    result := ah_ledger.exchange(e,op,t,p,asset,other,qty,output);
    IF result<>'new' THEN RETURN result; END IF;
    INSERT INTO ah_ledger.pool_swaps VALUES(e,op,p,t,ver,asset,qty,minimum,expected_x,expected_y,output);
    UPDATE ah_ledger.pools SET version=version+1 WHERE entity=e AND account=p;
    RETURN 'new';
END;
$$;
REVOKE ALL ON FUNCTION ah_ledger.pool_swap(bigint,bigint,bigint,bigint,bigint,bigint,numeric,numeric,numeric,numeric) FROM PUBLIC;
COMMIT;
