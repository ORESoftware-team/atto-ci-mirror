-- Reserved pool accounts must be changed through pool-aware operations.
-- All entry points remain invoker-rights and trusted-owner only. Internal
-- routines are NOT granted to application roles; owner can always bypass.
BEGIN;
ALTER FUNCTION ah_ledger.post(bigint,bigint,bigint[],bigint[],numeric[]) RENAME TO post_internal;
ALTER FUNCTION ah_ledger.exchange(bigint,bigint,bigint,bigint,bigint,bigint,numeric,numeric) RENAME TO exchange_internal;
ALTER FUNCTION ah_ledger.reverse(bigint,bigint,bigint) RENAME TO reverse_internal;

CREATE OR REPLACE FUNCTION ah_ledger.exchange_internal(
    p_entity bigint, p_operation bigint, p_left bigint, p_right bigint,
    p_asset_a bigint, p_asset_b bigint, p_amount_a numeric, p_amount_b numeric
) RETURNS text LANGUAGE plpgsql AS $$
DECLARE
    v_accounts bigint[];
    v_assets bigint[];
    v_amounts numeric[];
    v_prior ah_ledger.journal%ROWTYPE;
    v_result text;
    v_max constant numeric := 170141183460469231731687303715884105727;
BEGIN
    IF p_entity IS NULL OR p_entity <= 0 OR p_operation IS NULL OR p_operation <= 0
       OR p_left IS NULL OR p_left <= 0 OR p_right IS NULL OR p_right <= 0
       OR p_left = p_right OR p_asset_a IS NULL OR p_asset_b IS NULL
       OR p_asset_a NOT BETWEEN 1 AND 4294967295
       OR p_asset_b NOT BETWEEN 1 AND 4294967295 OR p_asset_a = p_asset_b
       OR p_amount_a IS NULL OR p_amount_b IS NULL
       OR p_amount_a NOT BETWEEN 1 AND v_max OR p_amount_b NOT BETWEEN 1 AND v_max
       OR p_amount_a <> trunc(p_amount_a) OR p_amount_b <> trunc(p_amount_b) THEN
        RETURN 'invalid';
    END IF;
    PERFORM 1 FROM ah_ledger.books WHERE entity = p_entity FOR UPDATE;
    IF NOT FOUND THEN RETURN 'unknown_book'; END IF;
    v_accounts := ARRAY[p_left,p_right,p_right,p_left];
    v_assets := ARRAY[p_asset_a,p_asset_a,p_asset_b,p_asset_b];
    v_amounts := ARRAY[-p_amount_a,p_amount_a,-p_amount_b,p_amount_b];
    SELECT * INTO v_prior FROM ah_ledger.journal
    WHERE entity = p_entity AND operation = p_operation;
    IF FOUND THEN
        IF EXISTS (SELECT 1 FROM ah_ledger.exchanges
                   WHERE entity = p_entity AND operation = p_operation)
           AND v_prior.accounts = v_accounts AND v_prior.assets = v_assets
           AND v_prior.amounts = v_amounts THEN
            RETURN 'replay';
        END IF;
        RETURN 'conflict';
    END IF;
    IF COALESCE((SELECT minor FROM ah_ledger.balances
                 WHERE entity=p_entity AND account=p_left AND asset=p_asset_a),0) < p_amount_a
       OR COALESCE((SELECT minor FROM ah_ledger.balances
                    WHERE entity=p_entity AND account=p_right AND asset=p_asset_b),0) < p_amount_b THEN
        RETURN 'insufficient_funds';
    END IF;
    v_result := ah_ledger.post_internal(p_entity,p_operation,v_accounts,v_assets,v_amounts);
    IF v_result <> 'new' THEN RETURN v_result; END IF;
    INSERT INTO ah_ledger.exchanges(entity,operation) VALUES (p_entity,p_operation);
    RETURN 'new';
END;
$$;

CREATE FUNCTION ah_ledger.post(
    p_entity bigint,p_operation bigint,p_accounts bigint[],p_assets bigint[],p_amounts numeric[]
) RETURNS text LANGUAGE plpgsql AS $$
BEGIN
    IF p_entity IS NULL OR p_operation IS NULL OR p_entity<=0 OR p_operation<=0 THEN RETURN 'invalid'; END IF;
    PERFORM 1 FROM ah_ledger.books WHERE entity=p_entity FOR UPDATE;
    IF NOT FOUND THEN RETURN 'unknown_book'; END IF;
    IF EXISTS (SELECT 1 FROM ah_ledger.pools WHERE entity=p_entity AND account=ANY(p_accounts)) THEN
        RETURN 'reserved_pool';
    END IF;
    RETURN ah_ledger.post_internal(p_entity,p_operation,p_accounts,p_assets,p_amounts);
END;
$$;

CREATE FUNCTION ah_ledger.exchange(
    p_entity bigint,p_operation bigint,p_left bigint,p_right bigint,
    p_asset_a bigint,p_asset_b bigint,p_amount_a numeric,p_amount_b numeric
) RETURNS text LANGUAGE plpgsql AS $$
BEGIN
    IF p_entity IS NULL OR p_operation IS NULL OR p_entity<=0 OR p_operation<=0 THEN RETURN 'invalid'; END IF;
    PERFORM 1 FROM ah_ledger.books WHERE entity=p_entity FOR UPDATE;
    IF NOT FOUND THEN RETURN 'unknown_book'; END IF;
    IF EXISTS (SELECT 1 FROM ah_ledger.pools WHERE entity=p_entity AND account IN (p_left,p_right)) THEN
        RETURN 'reserved_pool';
    END IF;
    RETURN ah_ledger.exchange_internal(p_entity,p_operation,p_left,p_right,p_asset_a,p_asset_b,p_amount_a,p_amount_b);
END;
$$;

CREATE FUNCTION ah_ledger.reverse(p_entity bigint,p_original bigint,p_reversal bigint)
RETURNS text LANGUAGE plpgsql AS $$
BEGIN
    IF p_entity IS NULL OR p_original IS NULL OR p_reversal IS NULL
       OR p_entity<=0 OR p_original<=0 OR p_reversal<=0 THEN RETURN 'invalid'; END IF;
    PERFORM 1 FROM ah_ledger.books WHERE entity=p_entity FOR UPDATE;
    IF NOT FOUND THEN RETURN 'unknown_book'; END IF;
    IF EXISTS (SELECT 1 FROM ah_ledger.journal j JOIN ah_ledger.pools c
               ON c.entity=j.entity AND c.account=ANY(j.accounts)
               WHERE j.entity=p_entity AND j.operation=p_original) THEN
        RETURN 'reserved_pool';
    END IF;
    RETURN ah_ledger.reverse_internal(p_entity,p_original,p_reversal);
END;
$$;

CREATE OR REPLACE FUNCTION ah_ledger.pool_swap(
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
    result := ah_ledger.exchange_internal(e,op,t,p,asset,other,qty,output);
    IF result<>'new' THEN RETURN result; END IF;
    INSERT INTO ah_ledger.pool_swaps VALUES(e,op,p,t,ver,asset,qty,minimum,expected_x,expected_y,output);
    UPDATE ah_ledger.pools SET version=version+1 WHERE entity=e AND account=p;
    RETURN 'new';
END;
$$;

CREATE OR REPLACE FUNCTION ah_ledger.liquidity(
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
    result:=ah_ledger.post_internal(e,op,ARRAY[o,p,o,p],ARRAY[cfg.asset_a,cfg.asset_a,cfg.asset_b,cfg.asset_b],ARRAY[-a,a,-b,b]);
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

REVOKE ALL ON ALL FUNCTIONS IN SCHEMA ah_ledger FROM PUBLIC;
COMMIT;
