-- Part 4 worker boundary checks. This file runs as hygienic_worker.
DO $$
DECLARE
  v_super boolean;
  v_bypass boolean;
  v_rls boolean;
  v_force boolean;
  v_preferences_rls boolean;
  v_preferences_force boolean;
  v_id bigint;
  v_blocked boolean := false;
BEGIN
  IF current_user <> 'hygienic_worker' THEN
    RAISE EXCEPTION 'test must run as hygienic_worker, got %', current_user;
  END IF;

  SELECT rolsuper, rolbypassrls INTO v_super, v_bypass
    FROM pg_roles WHERE rolname = current_user;
  IF v_super OR v_bypass THEN
    RAISE EXCEPTION 'worker role must not be superuser or bypass RLS';
  END IF;

  SELECT c.relrowsecurity, c.relforcerowsecurity INTO v_rls, v_force
    FROM pg_class c WHERE c.oid = 'app.payment_provider_observations'::regclass;
  IF NOT v_rls OR NOT v_force THEN
    RAISE EXCEPTION 'payment provider observations must enforce RLS';
  END IF;

  SELECT c.relrowsecurity, c.relforcerowsecurity
    INTO v_preferences_rls, v_preferences_force
    FROM pg_class c WHERE c.oid = 'app.notification_preferences'::regclass;
  IF NOT v_preferences_rls OR NOT v_preferences_force THEN
    RAISE EXCEPTION 'notification preferences must enforce RLS';
  END IF;
  IF has_table_privilege(current_user, 'app.notification_preferences', 'UPDATE')
     OR has_table_privilege(current_user, 'app.notification_preferences', 'INSERT') THEN
    RAISE EXCEPTION 'worker must not modify recipient consent preferences';
  END IF;

  IF NOT has_table_privilege(current_user, 'app.outbox', 'SELECT')
     OR NOT has_table_privilege(current_user, 'app.outbox', 'UPDATE')
     OR NOT has_table_privilege(current_user, 'app.outbox', 'DELETE')
     OR NOT has_table_privilege(current_user, 'app.outbox_dead_letters', 'INSERT') THEN
    RAISE EXCEPTION 'worker queue privileges are incomplete';
  END IF;

  IF NOT has_function_privilege(
       current_user,
       'app.record_verified_payout_result(uuid,text,text,bigint)',
       'EXECUTE'
     ) THEN
    RAISE EXCEPTION 'worker must be allowed to call the guarded payout settlement function';
  END IF;
  IF has_function_privilege(
       'hygienic_app',
       'app.record_verified_payout_result(uuid,text,text,bigint)',
       'EXECUTE'
     ) THEN
    RAISE EXCEPTION 'request API role must not call the guarded payout settlement function';
  END IF;
  IF NOT has_function_privilege(
       current_user,
       'app.record_verified_payment_result(uuid,text,text,bigint)',
       'EXECUTE'
     ) THEN
    RAISE EXCEPTION 'worker must be allowed to call the guarded payment settlement function';
  END IF;
  IF has_function_privilege(
       'hygienic_app',
       'app.record_verified_payment_result(uuid,text,text,bigint)',
       'EXECUTE'
     ) THEN
    RAISE EXCEPTION 'request API role must not call the guarded payment settlement function';
  END IF;
  BEGIN
    PERFORM app.record_verified_payment_result(
      gen_random_uuid(), 'missing-provider-ref', 'succeeded', 1
    );
    RAISE EXCEPTION 'payment settlement unexpectedly accepted a missing payment';
  EXCEPTION WHEN SQLSTATE 'P0002' THEN
    NULL;
  END;
  BEGIN
    PERFORM app.record_verified_payout_result(
      gen_random_uuid(), 'missing-provider-ref', 'succeeded', 1
    );
    RAISE EXCEPTION 'payout settlement unexpectedly accepted a missing payout';
  EXCEPTION WHEN SQLSTATE 'P0002' THEN
    NULL;
  END;

  IF NOT EXISTS (
    SELECT 1 FROM information_schema.columns
     WHERE table_schema = 'app' AND table_name = 'payments'
       AND column_name = 'provider_request_id'
  ) OR NOT EXISTS (
    SELECT 1 FROM information_schema.columns
     WHERE table_schema = 'app' AND table_name = 'payouts'
       AND column_name = 'provider_request_id'
  ) THEN
    RAISE EXCEPTION 'stable provider request IDs must exist on payments and payouts';
  END IF;

  IF NOT EXISTS (
    SELECT 1 FROM pg_class c
     WHERE c.oid = 'app.payout_provider_observations'::regclass
       AND c.relrowsecurity AND c.relforcerowsecurity
  ) THEN
    RAISE EXCEPTION 'payout provider observations must enforce RLS';
  END IF;

  IF NOT EXISTS (
    SELECT 1 FROM pg_indexes
     WHERE schemaname = 'app' AND indexname = 'outbox_dedupe_key_idx'
  ) OR NOT EXISTS (
    SELECT 1 FROM pg_indexes
     WHERE schemaname = 'app' AND indexname = 'notifications_idempotency_idx'
  ) THEN
    RAISE EXCEPTION 'outbox and notification idempotency indexes are required';
  END IF;

  INSERT INTO app.outbox(topic, aggregate_id, payload)
  VALUES ('test.part4.identity', gen_random_uuid(), '{}'::jsonb)
  RETURNING id INTO v_id;

  BEGIN
    UPDATE app.outbox SET payload = '{"tampered":true}'::jsonb WHERE id = v_id;
  EXCEPTION WHEN insufficient_privilege THEN
    v_blocked := true;
  END;

  IF NOT v_blocked THEN
    RAISE EXCEPTION 'outbox event payload mutation was not blocked';
  END IF;

  DELETE FROM app.outbox WHERE id = v_id;
END $$;
