-- Regression tests for the restricted checkout write boundary.
BEGIN;

DO $$
DECLARE
  v_proc record;
BEGIN
  IF has_table_privilege(current_user, 'app.audit_log', 'INSERT')
     OR has_table_privilege(current_user, 'app.payments', 'INSERT')
     OR has_table_privilege(current_user, 'app.outbox', 'INSERT') THEN
    RAISE EXCEPTION 'hygienic_app must not receive direct INSERT on audit, payments or outbox';
  END IF;

  IF NOT has_function_privilege(current_user, 'app.reserve_checkout_stock(uuid,uuid,integer,bigint)', 'EXECUTE')
     OR NOT has_function_privilege(current_user, 'app.record_checkout_order(uuid)', 'EXECUTE')
     OR NOT has_function_privilege(current_user, 'app.create_checkout_payment(uuid,text,text,text,text)', 'EXECUTE') THEN
    RAISE EXCEPTION 'runtime role is missing a constrained checkout function grant';
  END IF;

  IF has_function_privilege('anon', 'app.reserve_checkout_stock(uuid,uuid,integer,bigint)', 'EXECUTE')
     OR has_function_privilege('authenticated', 'app.record_checkout_order(uuid)', 'EXECUTE')
     OR has_function_privilege('hygienic_worker', 'app.create_checkout_payment(uuid,text,text,text,text)', 'EXECUTE') THEN
    RAISE EXCEPTION 'checkout SECURITY DEFINER functions were exposed to an unintended role';
  END IF;

  FOR v_proc IN
    SELECT p.proname, p.proconfig
    FROM pg_proc p
    JOIN pg_namespace n ON n.oid = p.pronamespace
    WHERE n.nspname = 'app'
      AND p.proname IN ('reserve_checkout_stock', 'record_checkout_order', 'create_checkout_payment')
  LOOP
    IF NOT (v_proc.proconfig @> ARRAY['search_path=pg_catalog, app, pg_temp']) THEN
      RAISE EXCEPTION 'function % does not pin search_path', v_proc.proname;
    END IF;
  END LOOP;

  BEGIN
    PERFORM app.reserve_checkout_stock(
      '00000000-0000-0000-0000-000000000001',
      '00000000-0000-0000-0000-000000000002',
      1,
      5000
    );
    RAISE EXCEPTION 'stock reservation must reject missing user context';
  EXCEPTION WHEN insufficient_privilege THEN
    NULL;
  END;
END
$$;

ROLLBACK;
