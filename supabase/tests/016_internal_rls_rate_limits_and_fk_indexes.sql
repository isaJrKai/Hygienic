-- Runs as hygienic_app: verify the nine internal RLS gaps are closed and
-- the API receives only its explicit reference-table and limiter permissions.
DO $$
DECLARE
  v_table text;
  v_rls boolean;
  v_force boolean;
  v_count integer;
  v_key bytea := decode(repeat('ab', 32), 'hex');
BEGIN
  IF current_user <> 'hygienic_app' THEN
    RAISE EXCEPTION 'test must run as hygienic_app, got %', current_user;
  END IF;

  IF (SELECT rolsuper OR rolbypassrls FROM pg_roles WHERE rolname = current_user) THEN
    RAISE EXCEPTION 'hygienic_app must not be superuser or bypass RLS';
  END IF;

  FOREACH v_table IN ARRAY ARRAY[
    'audit_log','outbox','outbox_dead_letters','platform_settings',
    'hygiene_domains','categories','delivery_zones',
    'order_transitions','booking_transitions'
  ] LOOP
    SELECT c.relrowsecurity, c.relforcerowsecurity
      INTO v_rls, v_force
      FROM pg_class c
     WHERE c.oid = format('app.%I', v_table)::regclass;

    IF NOT COALESCE(v_rls, false) OR NOT COALESCE(v_force, false) THEN
      RAISE EXCEPTION 'app.% must have RLS and FORCE RLS enabled', v_table;
    END IF;

    IF has_table_privilege('anon', format('app.%I', v_table), 'SELECT')
       OR has_table_privilege('anon', format('app.%I', v_table), 'INSERT')
       OR has_table_privilege('anon', format('app.%I', v_table), 'UPDATE')
       OR has_table_privilege('anon', format('app.%I', v_table), 'DELETE')
       OR has_table_privilege('authenticated', format('app.%I', v_table), 'SELECT')
       OR has_table_privilege('authenticated', format('app.%I', v_table), 'INSERT')
       OR has_table_privilege('authenticated', format('app.%I', v_table), 'UPDATE')
       OR has_table_privilege('authenticated', format('app.%I', v_table), 'DELETE') THEN
      RAISE EXCEPTION 'public client roles must have no privileges on app.%', v_table;
    END IF;
  END LOOP;

  IF has_table_privilege('hygienic_app', 'app.audit_log', 'SELECT')
     OR has_table_privilege('hygienic_app', 'app.outbox', 'SELECT')
     OR has_table_privilege('hygienic_app', 'app.outbox_dead_letters', 'SELECT')
     OR has_table_privilege('hygienic_app', 'app.platform_settings', 'SELECT') THEN
    RAISE EXCEPTION 'API role must not access internal audit, queue or platform-setting tables';
  END IF;

  IF NOT has_table_privilege('hygienic_app', 'app.categories', 'SELECT')
     OR NOT has_table_privilege('hygienic_app', 'app.hygiene_domains', 'SELECT')
     OR NOT has_table_privilege('hygienic_app', 'app.delivery_zones', 'SELECT')
     OR NOT has_table_privilege('hygienic_app', 'app.order_transitions', 'SELECT')
     OR NOT has_table_privilege('hygienic_app', 'app.booking_transitions', 'SELECT') THEN
    RAISE EXCEPTION 'API role reference-table read grants are incomplete';
  END IF;

  SELECT count(*) INTO v_count FROM app.categories;
  IF v_count = 0 THEN
    RAISE EXCEPTION 'categories should remain readable by the API role';
  END IF;

  IF NOT EXISTS (
    SELECT 1 FROM pg_class c
     WHERE c.oid = 'app.api_rate_limit_windows'::regclass
       AND c.relrowsecurity AND c.relforcerowsecurity
  ) THEN
    RAISE EXCEPTION 'API rate-limit windows must enforce RLS';
  END IF;

  IF has_table_privilege('anon','app.api_rate_limit_windows','SELECT')
     OR has_table_privilege('authenticated','app.api_rate_limit_windows','SELECT')
     OR has_table_privilege('hygienic_worker','app.api_rate_limit_windows','SELECT')
     OR has_table_privilege('hygienic_app','app.api_rate_limit_windows','DELETE') THEN
    RAISE EXCEPTION 'rate-limit windows must remain private, and API role must not delete buckets';
  END IF;

  INSERT INTO app.api_rate_limit_windows
    (bucket, bucket_key, window_started_at, request_count, expires_at)
  VALUES ('test.rate-limit', v_key, date_trunc('minute', now()), 1,
          date_trunc('minute', now()) + interval '2 minutes')
  ON CONFLICT (bucket, bucket_key, window_started_at)
  DO UPDATE SET request_count = EXCLUDED.request_count;

  UPDATE app.api_rate_limit_windows
     SET request_count = request_count + 1
   WHERE bucket = 'test.rate-limit' AND bucket_key = v_key;

  SELECT request_count INTO v_count
    FROM app.api_rate_limit_windows
   WHERE bucket = 'test.rate-limit' AND bucket_key = v_key;

  IF v_count <> 2 THEN
    RAISE EXCEPTION 'API role rate-limit atomic counter did not work';
  END IF;

  SELECT count(*) INTO v_count
    FROM pg_indexes
   WHERE schemaname = 'app'
     AND indexname IN (
       'addresses_zone_id_fk_idx','bookings_category_id_fk_idx',
       'bookings_guardian_user_id_fk_idx','bookings_service_id_fk_idx',
       'cart_items_variant_id_fk_idx','categories_parent_id_fk_idx',
       'consult_messages_sender_user_id_fk_idx','consult_reviews_client_user_id_fk_idx',
       'consult_reviews_specialist_id_fk_idx','inventory_movements_vendor_id_fk_idx',
       'order_items_product_id_fk_idx','order_items_variant_id_fk_idx',
       'order_items_vendor_id_fk_idx','orders_zone_id_fk_idx',
       'payout_destination_changes_vendor_id_fk_idx','payout_destination_changes_specialist_id_fk_idx',
       'product_images_vendor_id_fk_idx','quotes_address_id_fk_idx','quotes_agent_id_fk_idx',
       'quotes_cart_id_fk_idx','reviews_user_id_fk_idx','reviews_vendor_id_fk_idx',
       'service_appointment_reservations_provider_member_fk_idx',
       'service_appointment_reservations_provider_location_fk_idx',
       'service_appointment_reservations_provider_offering_fk_idx',
       'service_appointment_reservations_rescheduled_to_fk_idx',
       'service_offering_availability_exceptions_provider_member_fk_idx',
       'service_offering_availability_exceptions_provider_offering_fk_idx',
       'service_offering_availability_rules_provider_member_fk_idx',
       'service_offerings_created_by_user_id_fk_idx',
       'service_provider_members_invited_by_fk_idx',
       'specialist_categories_category_id_fk_idx'
     );

  IF v_count <> 32 THEN
    RAISE EXCEPTION 'expected 32 advisor-recommended FK indexes, found %', v_count;
  END IF;

  WITH actions AS (
    SELECT tablename,
           CASE WHEN cmd = 'ALL'
             THEN ARRAY['SELECT','INSERT','UPDATE','DELETE']::text[]
             ELSE ARRAY[cmd]::text[]
           END AS commands
      FROM pg_policies
     WHERE schemaname = 'app'
       AND permissive = 'PERMISSIVE'
  )
  SELECT count(*) INTO v_count
    FROM (
      SELECT tablename, expanded.action
        FROM actions
        CROSS JOIN LATERAL unnest(commands) AS expanded(action)
       GROUP BY tablename, expanded.action
      HAVING count(*) > 1
    ) AS overlapping;

  IF v_count <> 0 THEN
    RAISE EXCEPTION 'found % tables with multiple permissive policies for the same command', v_count;
  END IF;
END $$;
