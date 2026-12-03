-- Isolated simulation database only. Trusted database owner, not a public API.
BEGIN;
CREATE SCHEMA ah_ledger;
REVOKE ALL ON SCHEMA ah_ledger FROM PUBLIC;
CREATE DOMAIN ah_ledger.minor AS numeric CHECK (
    VALUE = trunc(VALUE) AND
    VALUE BETWEEN -170141183460469231731687303715884105728::numeric
              AND 170141183460469231731687303715884105727::numeric
);
CREATE TABLE ah_ledger.books (
    entity bigint PRIMARY KEY CHECK (entity > 0)
);
CREATE TABLE ah_ledger.journal (
    entity bigint NOT NULL REFERENCES ah_ledger.books(entity),
    operation bigint NOT NULL CHECK (operation > 0),
    accounts bigint[] NOT NULL,
    assets bigint[] NOT NULL,
    amounts numeric[] NOT NULL,
    PRIMARY KEY (entity, operation)
);
CREATE TABLE ah_ledger.balances (
    entity bigint NOT NULL REFERENCES ah_ledger.books(entity),
    account bigint NOT NULL CHECK (account > 0),
    asset bigint NOT NULL CHECK (asset BETWEEN 1 AND 4294967295),
    minor ah_ledger.minor NOT NULL,
    PRIMARY KEY (entity, account, asset)
);

-- Exact ordered replay; one book row serializes all writes for that entity.
-- The domain and explicit intermediate checks preserve signed i128 semantics.
CREATE FUNCTION ah_ledger.post(
    p_entity bigint, p_operation bigint, p_accounts bigint[],
    p_assets bigint[], p_amounts numeric[]
) RETURNS text LANGUAGE plpgsql AS $$
DECLARE
    v_prior ah_ledger.journal%ROWTYPE;
    v_n integer;
    v_i integer;
    v_totals jsonb := '{}'::jsonb;
    v_asset_key text;
    v_total numeric;
    v_balance numeric;
    v_min constant numeric := -170141183460469231731687303715884105728;
    v_max constant numeric := 170141183460469231731687303715884105727;
BEGIN
    IF p_entity IS NULL OR p_operation IS NULL OR p_entity <= 0 OR p_operation <= 0 THEN
        RETURN 'invalid';
    END IF;
    PERFORM 1 FROM ah_ledger.books WHERE entity = p_entity FOR UPDATE;
    IF NOT FOUND THEN RETURN 'unknown_book'; END IF;

    SELECT * INTO v_prior FROM ah_ledger.journal
    WHERE entity = p_entity AND operation = p_operation;
    IF FOUND THEN
        IF v_prior.accounts = p_accounts AND v_prior.assets = p_assets
           AND v_prior.amounts = p_amounts THEN
            RETURN 'replay';
        END IF;
        RETURN 'conflict';
    END IF;

    v_n := cardinality(p_accounts);
    IF p_accounts IS NULL OR p_assets IS NULL OR p_amounts IS NULL
       OR v_n NOT BETWEEN 2 AND 1024
       OR cardinality(p_assets) <> v_n OR cardinality(p_amounts) <> v_n
       OR array_ndims(p_accounts) <> 1 OR array_ndims(p_assets) <> 1
       OR array_ndims(p_amounts) <> 1
       OR array_lower(p_accounts,1) <> 1 OR array_lower(p_assets,1) <> 1
       OR array_lower(p_amounts,1) <> 1 THEN
        RETURN 'invalid';
    END IF;
    FOR v_i IN 1..v_n LOOP
        IF p_accounts[v_i] IS NULL OR p_accounts[v_i] <= 0
           OR p_assets[v_i] IS NULL OR p_assets[v_i] NOT BETWEEN 1 AND 4294967295
           OR p_amounts[v_i] IS NULL OR p_amounts[v_i] = 0
           OR p_amounts[v_i] <> trunc(p_amounts[v_i])
           OR p_amounts[v_i] NOT BETWEEN v_min AND v_max THEN
            RETURN 'invalid';
        END IF;
    END LOOP;

    -- Exception block is a PostgreSQL subtransaction. Any rejected posting
    -- discards every staged balance change and leaves the operation ID unused.
    BEGIN
        FOR v_i IN 1..v_n LOOP
            v_asset_key := p_assets[v_i]::text;
            v_total := COALESCE((v_totals ->> v_asset_key)::numeric, 0) + p_amounts[v_i];
            IF v_total NOT BETWEEN v_min AND v_max THEN
                RAISE EXCEPTION USING ERRCODE = 'AH001', MESSAGE = 'asset total overflow';
            END IF;
            v_totals := jsonb_set(v_totals, ARRAY[v_asset_key], to_jsonb(v_total));

            SELECT minor INTO v_balance FROM ah_ledger.balances
            WHERE entity = p_entity AND account = p_accounts[v_i] AND asset = p_assets[v_i];
            v_balance := COALESCE(v_balance, 0) + p_amounts[v_i];
            IF v_balance NOT BETWEEN v_min AND v_max THEN
                RAISE EXCEPTION USING ERRCODE = 'AH001', MESSAGE = 'balance overflow';
            END IF;
            INSERT INTO ah_ledger.balances(entity, account, asset, minor)
            VALUES (p_entity, p_accounts[v_i], p_assets[v_i], v_balance)
            ON CONFLICT (entity, account, asset) DO UPDATE SET minor = EXCLUDED.minor;
        END LOOP;
        IF EXISTS (SELECT 1 FROM jsonb_each_text(v_totals) AS t WHERE t.value::numeric <> 0) THEN
            RAISE EXCEPTION USING ERRCODE = 'AH002', MESSAGE = 'unbalanced';
        END IF;
        INSERT INTO ah_ledger.journal(entity, operation, accounts, assets, amounts)
        VALUES (p_entity, p_operation, p_accounts, p_assets, p_amounts);
    EXCEPTION
        WHEN SQLSTATE 'AH001' THEN RETURN 'overflow';
        WHEN SQLSTATE 'AH002' THEN RETURN 'unbalanced';
    END;
    RETURN 'new';
END;
$$;
REVOKE ALL ON ALL FUNCTIONS IN SCHEMA ah_ledger FROM PUBLIC;
COMMIT;
