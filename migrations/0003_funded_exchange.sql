-- Synthetic funded two-asset exchange. Caller authenticates both accounts,
-- quote and operation identity separately. No real funds or AMM authority.
BEGIN;
CREATE TABLE ah_ledger.exchanges (
    entity bigint NOT NULL,
    operation bigint NOT NULL,
    PRIMARY KEY (entity, operation),
    FOREIGN KEY (entity, operation) REFERENCES ah_ledger.journal(entity, operation)
);
REVOKE ALL ON ah_ledger.exchanges FROM PUBLIC;

CREATE FUNCTION ah_ledger.exchange(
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
    v_result := ah_ledger.post(p_entity,p_operation,v_accounts,v_assets,v_amounts);
    IF v_result <> 'new' THEN RETURN v_result; END IF;
    INSERT INTO ah_ledger.exchanges(entity,operation) VALUES (p_entity,p_operation);
    RETURN 'new';
END;
$$;
REVOKE ALL ON FUNCTION ah_ledger.exchange(bigint,bigint,bigint,bigint,bigint,bigint,numeric,numeric) FROM PUBLIC;
COMMIT;
