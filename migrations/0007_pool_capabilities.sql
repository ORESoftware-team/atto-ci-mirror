-- Synthetic service boundary. Install as a trusted dedicated schema owner.
-- Login provisioning and capability assignment are owner-only operations.
BEGIN;
CREATE ROLE ah_pool_client NOLOGIN NOSUPERUSER NOCREATEDB NOCREATEROLE NOREPLICATION NOBYPASSRLS;
CREATE TABLE ah_ledger.pool_capabilities (
    login_name name NOT NULL,
    entity bigint NOT NULL,
    pool bigint NOT NULL,
    account bigint NOT NULL CHECK (account>0 AND account<>pool),
    PRIMARY KEY (login_name,entity,pool,account),
    FOREIGN KEY (entity,pool) REFERENCES ah_ledger.pools(entity,account)
);
REVOKE ALL ON ah_ledger.pool_capabilities FROM PUBLIC,ah_pool_client;
CREATE FUNCTION ah_ledger.client_swap(e bigint,op bigint,p bigint,t bigint,ver bigint,asset bigint,
    qty numeric,minimum numeric,expected_x numeric,expected_y numeric)
RETURNS text LANGUAGE plpgsql SECURITY DEFINER SET search_path=pg_catalog,pg_temp AS $$
BEGIN
    -- Serialize with financial mutations. Lock the capability row so a
    -- concurrent owner revocation cannot pass an already admitted request.
    PERFORM 1 FROM ah_ledger.books WHERE entity=e FOR UPDATE;
    PERFORM 1 FROM ah_ledger.pool_capabilities
      WHERE login_name=session_user AND entity=e AND pool=p AND account=t FOR SHARE;
    IF NOT FOUND THEN RETURN 'denied'; END IF;
    RETURN ah_ledger.pool_swap(e,op,p,t,ver,asset,qty,minimum,expected_x,expected_y);
END;
$$;
CREATE FUNCTION ah_ledger.client_liquidity(e bigint,op bigint,p bigint,o bigint,is_mint boolean,q numeric,
    ver bigint,lim_a numeric,lim_b numeric,exp_a numeric,exp_b numeric,exp_s numeric)
RETURNS text LANGUAGE plpgsql SECURITY DEFINER SET search_path=pg_catalog,pg_temp AS $$
BEGIN
    PERFORM 1 FROM ah_ledger.books WHERE entity=e FOR UPDATE;
    PERFORM 1 FROM ah_ledger.pool_capabilities
      WHERE login_name=session_user AND entity=e AND pool=p AND account=o FOR SHARE;
    IF NOT FOUND THEN RETURN 'denied'; END IF;
    RETURN ah_ledger.liquidity(e,op,p,o,is_mint,q,ver,lim_a,lim_b,exp_a,exp_b,exp_s);
END;
$$;
REVOKE ALL ON ALL FUNCTIONS IN SCHEMA ah_ledger FROM PUBLIC,ah_pool_client;
REVOKE ALL ON ALL TABLES IN SCHEMA ah_ledger FROM PUBLIC,ah_pool_client;
GRANT USAGE ON SCHEMA ah_ledger TO ah_pool_client;
GRANT EXECUTE ON FUNCTION ah_ledger.client_swap(bigint,bigint,bigint,bigint,bigint,bigint,numeric,numeric,numeric,numeric) TO ah_pool_client;
GRANT EXECUTE ON FUNCTION ah_ledger.client_liquidity(bigint,bigint,bigint,bigint,boolean,numeric,bigint,numeric,numeric,numeric,numeric,numeric) TO ah_pool_client;
COMMIT;
