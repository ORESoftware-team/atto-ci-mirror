-- Trusted simulation-only liquidity bookkeeping. No public grants.
BEGIN;
CREATE TABLE ah_ledger.pool_share_supply (
    entity bigint NOT NULL,
    pool bigint NOT NULL,
    supply ah_ledger.minor NOT NULL CHECK (supply > 0),
    PRIMARY KEY (entity,pool),
    FOREIGN KEY (entity,pool) REFERENCES ah_ledger.pools(entity,account)
);
CREATE TABLE ah_ledger.pool_share_owners (
    entity bigint NOT NULL,
    pool bigint NOT NULL,
    owner bigint NOT NULL CHECK (owner > 0),
    shares ah_ledger.minor NOT NULL CHECK (shares > 0),
    PRIMARY KEY (entity,pool,owner),
    FOREIGN KEY (entity,pool) REFERENCES ah_ledger.pool_share_supply(entity,pool)
);
CREATE TABLE ah_ledger.liquidity_receipts (
    entity bigint NOT NULL,
    operation bigint NOT NULL,
    pool bigint NOT NULL,
    owner bigint NOT NULL,
    mint boolean NOT NULL,
    quantity ah_ledger.minor NOT NULL,
    version bigint NOT NULL,
    limit_a ah_ledger.minor NOT NULL,
    limit_b ah_ledger.minor NOT NULL,
    reserve_a ah_ledger.minor NOT NULL,
    reserve_b ah_ledger.minor NOT NULL,
    supply ah_ledger.minor NOT NULL,
    PRIMARY KEY (entity,operation),
    FOREIGN KEY (entity,operation) REFERENCES ah_ledger.journal(entity,operation),
    FOREIGN KEY (entity,pool) REFERENCES ah_ledger.pool_share_supply(entity,pool)
);
REVOKE ALL ON ah_ledger.pool_share_supply,ah_ledger.pool_share_owners,ah_ledger.liquidity_receipts FROM PUBLIC;

-- Initial ownership is explicitly assigned by the trusted initializer.
-- No deposits, withdrawals, or real-world ownership inferred here.
CREATE FUNCTION ah_ledger.seed_shares(e bigint,p bigint,o bigint,s numeric)
RETURNS text LANGUAGE plpgsql AS $$
BEGIN
    IF e IS NULL OR p IS NULL OR o IS NULL OR s IS NULL OR e<=0 OR p<=0 OR o<=0 OR p=o
       OR s NOT BETWEEN 1 AND 170141183460469231731687303715884105727::numeric
       OR s<>trunc(s) THEN RETURN 'invalid'; END IF;
    PERFORM 1 FROM ah_ledger.books WHERE entity=e FOR UPDATE;
    IF NOT FOUND THEN RETURN 'unknown_book'; END IF;
    IF NOT EXISTS (SELECT 1 FROM ah_ledger.pools WHERE entity=e AND account=p AND version=0)
       OR EXISTS (SELECT 1 FROM ah_ledger.pools WHERE entity=e AND account=o) THEN RETURN 'invalid'; END IF;
    IF EXISTS (SELECT 1 FROM ah_ledger.pool_share_supply WHERE entity=e AND pool=p) THEN RETURN 'conflict'; END IF;
    IF NOT EXISTS (SELECT 1 FROM ah_ledger.pools c JOIN ah_ledger.balances a
        ON a.entity=c.entity AND a.account=c.account AND a.asset=c.asset_a
        JOIN ah_ledger.balances b ON b.entity=c.entity AND b.account=c.account AND b.asset=c.asset_b
        WHERE c.entity=e AND c.account=p AND a.minor>0 AND b.minor>0) THEN RETURN 'invalid'; END IF;
    INSERT INTO ah_ledger.pool_share_supply VALUES(e,p,s);
    INSERT INTO ah_ledger.pool_share_owners VALUES(e,p,o,s);
    RETURN 'new';
END;
$$;

CREATE FUNCTION ah_ledger.liquidity(
    e bigint,op bigint,p bigint,o bigint,is_mint boolean,q numeric,ver bigint,
    lim_a numeric,lim_b numeric,exp_a numeric,exp_b numeric,exp_s numeric
) RETURNS text LANGUAGE plpgsql AS $$
DECLARE
    cfg ah_ledger.pools%ROWTYPE;
    receipt ah_ledger.liquidity_receipts%ROWTYPE;
    x numeric;
    y numeric;
    s numeric;
    owned numeric;
    a numeric;
    b numeric;
    new_s numeric;
    new_owned numeric;
    result text;
    mx constant numeric := 170141183460469231731687303715884105727;
BEGIN
    IF e IS NULL OR op IS NULL OR p IS NULL OR o IS NULL OR is_mint IS NULL OR ver IS NULL
       OR e<=0 OR op<=0 OR p<=0 OR o<=0 OR p=o OR ver<0
       OR q IS NULL OR lim_a IS NULL OR lim_b IS NULL OR exp_a IS NULL OR exp_b IS NULL OR exp_s IS NULL
       OR q NOT BETWEEN 1 AND mx OR lim_a NOT BETWEEN 0 AND mx OR lim_b NOT BETWEEN 0 AND mx
       OR exp_a NOT BETWEEN 1 AND mx OR exp_b NOT BETWEEN 1 AND mx OR exp_s NOT BETWEEN 1 AND mx
       OR q<>trunc(q) OR lim_a<>trunc(lim_a) OR lim_b<>trunc(lim_b)
       OR exp_a<>trunc(exp_a) OR exp_b<>trunc(exp_b) OR exp_s<>trunc(exp_s) THEN RETURN 'invalid'; END IF;
    PERFORM 1 FROM ah_ledger.books WHERE entity=e FOR UPDATE;
    IF NOT FOUND THEN RETURN 'unknown_book'; END IF;
    SELECT * INTO receipt FROM ah_ledger.liquidity_receipts WHERE entity=e AND operation=op;
    IF FOUND THEN
        IF (receipt.pool,receipt.owner,receipt.mint,receipt.quantity,receipt.version,
            receipt.limit_a,receipt.limit_b,receipt.reserve_a,receipt.reserve_b,receipt.supply)
          = (p,o,is_mint,q,ver,lim_a,lim_b,exp_a,exp_b,exp_s) THEN RETURN 'replay'; END IF;
        RETURN 'conflict';
    END IF;
    IF EXISTS (SELECT 1 FROM ah_ledger.journal WHERE entity=e AND operation=op) THEN RETURN 'conflict'; END IF;
    SELECT * INTO cfg FROM ah_ledger.pools WHERE entity=e AND account=p;
    IF NOT FOUND THEN RETURN 'unknown_pool'; END IF;
    IF EXISTS (SELECT 1 FROM ah_ledger.pools WHERE entity=e AND account=o) THEN RETURN 'invalid'; END IF;
    SELECT supply INTO s FROM ah_ledger.pool_share_supply WHERE entity=e AND pool=p;
    SELECT minor INTO x FROM ah_ledger.balances WHERE entity=e AND account=p AND asset=cfg.asset_a;
    SELECT minor INTO y FROM ah_ledger.balances WHERE entity=e AND account=p AND asset=cfg.asset_b;
    IF cfg.version<>ver OR x IS DISTINCT FROM exp_a OR y IS DISTINCT FROM exp_b OR s IS DISTINCT FROM exp_s THEN RETURN 'stale'; END IF;
    IF ver=9223372036854775807 THEN RETURN 'overflow'; END IF;
    SELECT COALESCE((SELECT shares FROM ah_ledger.pool_share_owners WHERE entity=e AND pool=p AND owner=o),0) INTO owned;
    IF is_mint THEN
        a:=div(x*q+s-1,s); b:=div(y*q+s-1,s);
        new_s:=s+q; new_owned:=owned+q;
        IF a>lim_a OR b>lim_b THEN RETURN 'limit'; END IF;
        IF new_s>mx OR new_owned>mx OR x+a>mx OR y+b>mx THEN RETURN 'overflow'; END IF;
        IF COALESCE((SELECT minor FROM ah_ledger.balances WHERE entity=e AND account=o AND asset=cfg.asset_a),0)<a
          OR COALESCE((SELECT minor FROM ah_ledger.balances WHERE entity=e AND account=o AND asset=cfg.asset_b),0)<b
          THEN RETURN 'insufficient_funds'; END IF;
    ELSE
        IF q>owned OR q>=s THEN RETURN 'insufficient_shares'; END IF;
        a:=div(x*q,s); b:=div(y*q,s);
        IF a=0 OR b=0 THEN RETURN 'dust'; END IF;
        IF a<lim_a OR b<lim_b THEN RETURN 'limit'; END IF;
        new_s:=s-q; new_owned:=owned-q;
        a:=-a; b:=-b;
    END IF;
    result:=ah_ledger.post(e,op,ARRAY[o,p,o,p],ARRAY[cfg.asset_a,cfg.asset_a,cfg.asset_b,cfg.asset_b],ARRAY[-a,a,-b,b]);
    IF result<>'new' THEN RETURN result; END IF;
    UPDATE ah_ledger.pool_share_supply SET supply=new_s WHERE entity=e AND pool=p;
    IF new_owned=0 THEN
        DELETE FROM ah_ledger.pool_share_owners WHERE entity=e AND pool=p AND owner=o;
    ELSE
        INSERT INTO ah_ledger.pool_share_owners VALUES(e,p,o,new_owned)
        ON CONFLICT(entity,pool,owner) DO UPDATE SET shares=EXCLUDED.shares;
    END IF;
    INSERT INTO ah_ledger.liquidity_receipts VALUES(e,op,p,o,is_mint,q,ver,lim_a,lim_b,exp_a,exp_b,exp_s);
    UPDATE ah_ledger.pools SET version=version+1 WHERE entity=e AND account=p;
    RETURN 'new';
END;
$$;
REVOKE ALL ON FUNCTION ah_ledger.seed_shares(bigint,bigint,bigint,numeric) FROM PUBLIC;
REVOKE ALL ON FUNCTION ah_ledger.liquidity(bigint,bigint,bigint,bigint,boolean,numeric,bigint,numeric,numeric,numeric,numeric,numeric) FROM PUBLIC;
COMMIT;
