-- Simulation-only additive migration. Run as the trusted database owner.
BEGIN;
CREATE TABLE ah_ledger.reversals (
    entity bigint NOT NULL,
    original bigint NOT NULL,
    reversal bigint NOT NULL,
    PRIMARY KEY (entity, original),
    UNIQUE (entity, reversal),
    CHECK (original <> reversal),
    FOREIGN KEY (entity, original) REFERENCES ah_ledger.journal(entity, operation),
    FOREIGN KEY (entity, reversal) REFERENCES ah_ledger.journal(entity, operation)
);
REVOKE ALL ON ah_ledger.reversals FROM PUBLIC;

-- Serialize with post() using the same per-book row. Derive compensation
-- exclusively from immutable journal data, reversing the original order.
-- No grants or SECURITY DEFINER: authorization remains an external gate.
CREATE FUNCTION ah_ledger.reverse(
    p_entity bigint, p_original bigint, p_reversal bigint
) RETURNS text LANGUAGE plpgsql AS $$
DECLARE
    v_prior bigint;
    v_entry ah_ledger.journal%ROWTYPE;
    v_accounts bigint[];
    v_assets bigint[];
    v_amounts numeric[];
    v_result text;
BEGIN
    IF p_entity IS NULL OR p_original IS NULL OR p_reversal IS NULL
       OR p_entity <= 0 OR p_original <= 0 OR p_reversal <= 0 THEN
        RETURN 'invalid';
    END IF;
    PERFORM 1 FROM ah_ledger.books WHERE entity = p_entity FOR UPDATE;
    IF NOT FOUND THEN RETURN 'unknown_book'; END IF;
    SELECT reversal INTO v_prior FROM ah_ledger.reversals
    WHERE entity = p_entity AND original = p_original;
    IF FOUND THEN
        IF v_prior = p_reversal THEN RETURN 'replay'; END IF;
        RETURN 'already_reversed';
    END IF;
    IF EXISTS (SELECT 1 FROM ah_ledger.reversals
               WHERE entity = p_entity AND reversal = p_original) THEN
        RETURN 'reversal_of_reversal';
    END IF;
    IF p_original = p_reversal OR EXISTS (
        SELECT 1 FROM ah_ledger.journal
        WHERE entity = p_entity AND operation = p_reversal
    ) THEN RETURN 'conflict'; END IF;
    SELECT * INTO v_entry FROM ah_ledger.journal
    WHERE entity = p_entity AND operation = p_original;
    IF NOT FOUND THEN RETURN 'unknown_original'; END IF;
    IF -170141183460469231731687303715884105728::numeric = ANY(v_entry.amounts) THEN
        RETURN 'overflow';
    END IF;
    SELECT array_agg(v_entry.accounts[i] ORDER BY i DESC),
           array_agg(v_entry.assets[i] ORDER BY i DESC),
           array_agg(-v_entry.amounts[i] ORDER BY i DESC)
    INTO v_accounts, v_assets, v_amounts
    FROM generate_subscripts(v_entry.amounts, 1) AS s(i);
    v_result := ah_ledger.post(p_entity, p_reversal, v_accounts, v_assets, v_amounts);
    IF v_result <> 'new' THEN RETURN v_result; END IF;
    -- Any error here aborts the containing statement, including post().
    INSERT INTO ah_ledger.reversals(entity, original, reversal)
    VALUES (p_entity, p_original, p_reversal);
    RETURN 'new';
END;
$$;
REVOKE ALL ON FUNCTION ah_ledger.reverse(bigint, bigint, bigint) FROM PUBLIC;
COMMIT;
