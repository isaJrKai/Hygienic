-- Part 4 worker boundary checks. This file runs as hygienic_worker.
DO $$
DECLARE
  v_table text;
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

  -- Internal queue, audit, settings and reference tables must all enforce RLS.
  PERFORM set_config('app.role', 'system', true);
  FOREACH v_table IN ARRAY ARRAY[
    'audit_log','outbox','outbox_dead_letters','platform_settings',
    'hygiene_domains','categories','delivery_zones',
    'order_transitions','booking_transitions'
  ] LOOP
    SELECT c.relrowsecurity, c.relforcerowsecurity INTO v_rls, v_force
      FROM pg_class c WHERE c.oid = format('app.%I', v_table)::regclass;
    IF NOT COALESCE(v_rls, false) OR NOT COALESCE(v_force, false) THEN
      RAISE EXCEPTION 'app.% must have RLS and FORCE RLS enabled', v_table;
    END IF;
  END LOOP;

  IF NOT has_table_privilege(current_user, 'app.audit_log', 'SELECT')
     OR NOT has_table_privilege(current_user, 'app.audit_log', 'INSERT')
     OR has_table_privilege(current_user, 'app.audit_log', 'UPDATE')
     OR has_table_privilege(current_user, 'app.audit_log', 'DELETE') THEN
    RAISE EXCEPTION 'worker audit-log privileges must be read/append only';
  END IF;
  IF NOT has_table_privilege(current_user, 'app.platform_settings', 'SELECT')
     OR has_table_privilege(current_user, 'app.platform_settings', 'INSERT')
     OR has_table_privilege(current_user, 'app.platform_settings', 'UPDATE')
     OR has_table_privilege(current_user, 'app.platform_settings', 'DELETE') THEN
    RAISE EXCEPTION 'worker platform-settings privileges must be read only';
  END IF;
  IF NOT has_table_privilege(current_user, 'app.outbox_dead_letters', 'SELECT')
     OR NOT has_table_privilege(current_user, 'app.outbox_dead_letters', 'INSERT')
     OR NOT has_table_privilege(current_user, 'app.outbox_dead_letters', 'UPDATE')
     OR has_table_privilege(current_user, 'app.outbox_dead_letters', 'DELETE') THEN
    RAISE EXCEPTION 'worker dead-letter privileges are not least-privilege';
  END IF;
  IF has_table_privilege(current_user, 'app.api_rate_limit_windows', 'SELECT') THEN
    RAISE EXCEPTION 'worker must not read API rate-limit client buckets';
  END IF;

  IF NOT has_function_privilege(
       current_user, 'app.prune_api_rate_limit_windows(integer)', 'EXECUTE'
     ) THEN
    RAISE EXCEPTION 'worker must be allowed to run bounded rate-limit expiry cleanup';
  END IF;
  IF has_function_privilege(
       'hygienic_app', 'app.prune_api_rate_limit_windows(integer)', 'EXECUTE'
     ) THEN
    RAISE EXCEPTION 'request API role must not run worker-only rate-limit cleanup';
  END IF;

  IF (SELECT count(*) FROM app.platform_settings) < 1
     OR (SELECT count(*) FROM app.categories) < 1
     OR (SELECT count(*) FROM app.hygiene_domains) < 1
     OR (SELECT count(*) FROM app.delivery_zones) < 1
     OR (SELECT count(*) FROM app.order_transitions) < 1
     OR (SELECT count(*) FROM app.booking_transitions) < 1 THEN
    RAISE EXCEPTION 'worker must retain read access to reference and settings tables';
  END IF;

  INSERT INTO app.audit_log(actor_role, action, entity_type)
  VALUES ('system', 'test.part6.worker_append', 'test');

  INSERT INTO app.outbox_dead_letters
    (id, topic, aggregate_id, payload, attempts, last_error)
  VALUES (
    -(extract(epoch FROM clock_timestamp()) * 1000000)::bigint,
    'test.part6.deadletter',
    gen_random_uuid(),
    '{}'::jsonb,
    1,
    'TestError'
  );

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
