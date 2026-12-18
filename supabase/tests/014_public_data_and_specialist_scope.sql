BEGIN;

DO $$
DECLARE
  v_table text;
  v_specialist uuid;
  v_service uuid;
  v_category uuid;
  v_day date := CURRENT_DATE + 7;
  v_slots integer;
  v_blocked boolean := false;
BEGIN
  -- Browser roles have no table/view-level access to the application schema.
  IF EXISTS (
    SELECT 1
    FROM pg_class c
    JOIN pg_namespace n ON n.oid = c.relnamespace
    WHERE n.nspname = 'app'
      AND c.relkind IN ('r','p','v','m','f')
      AND (
        has_table_privilege('anon', c.oid, 'SELECT')
        OR has_table_privilege('authenticated', c.oid, 'SELECT')
      )
  ) THEN
    RAISE EXCEPTION 'a browser role retains direct application table/view SELECT';
  END IF;

  IF EXISTS (
    SELECT 1
    FROM pg_class seq
    JOIN pg_namespace n ON n.oid = seq.relnamespace
    WHERE n.nspname = 'app'
      AND seq.relkind = 'S'
      AND (
        has_sequence_privilege('anon', seq.oid, 'USAGE')
        OR has_sequence_privilege('anon', seq.oid, 'SELECT')
        OR has_sequence_privilege('authenticated', seq.oid, 'USAGE')
        OR has_sequence_privilege('authenticated', seq.oid, 'SELECT')
      )
  ) THEN
    RAISE EXCEPTION 'a browser role retains direct access to an application sequence';
  END IF;

  -- Storage RLS receives only the narrow columns it must inspect.
  IF has_column_privilege('anon', 'app.bookings', 'id', 'SELECT')
     OR NOT has_column_privilege('authenticated', 'app.bookings', 'id', 'SELECT')
     OR NOT has_column_privilege('authenticated', 'app.bookings', 'client_user_id', 'SELECT')
     OR NOT has_column_privilege('authenticated', 'app.bookings', 'specialist_id', 'SELECT')
     OR NOT has_column_privilege('authenticated', 'app.bookings', 'status', 'SELECT')
     OR has_column_privilege('authenticated', 'app.bookings', 'client_reason_cipher', 'SELECT')
     OR NOT has_column_privilege('authenticated', 'app.vendors', 'id', 'SELECT')
     OR NOT has_column_privilege('authenticated', 'app.vendors', 'status', 'SELECT')
     OR has_column_privilege('authenticated', 'app.vendors', 'payout_phone_e164', 'SELECT') THEN
    RAISE EXCEPTION 'Storage RLS column boundary is incomplete or over-broad';
  END IF;

  IF has_function_privilege('anon', 'app.available_slots(uuid,uuid,date,date,uuid)', 'EXECUTE')
     OR has_function_privilege('authenticated', 'app.available_slots(uuid,uuid,date,date,uuid)', 'EXECUTE')
     OR has_function_privilege('authenticated', 'app.anonymise_profile(uuid)', 'EXECUTE')
     OR NOT has_function_privilege('authenticated', 'app.current_user_id()', 'EXECUTE')
     OR NOT has_function_privilege('authenticated', 'app.current_specialist_id()', 'EXECUTE')
     OR NOT has_function_privilege('authenticated', 'app.is_order_rider(uuid)', 'EXECUTE') THEN
    RAISE EXCEPTION 'application RPC boundary or Storage identity helpers are misconfigured';
  END IF;

  IF NOT has_table_privilege('hygienic_app', 'app.vendors', 'SELECT')
     OR NOT has_table_privilege('hygienic_app', 'app.specialists', 'SELECT')
     OR NOT has_table_privilege('hygienic_app', 'app.products', 'SELECT')
     OR NOT has_table_privilege('hygienic_app', 'app.specialist_categories', 'INSERT')
     OR NOT has_table_privilege('hygienic_app', 'app.specialist_categories', 'DELETE')
     OR NOT has_function_privilege('hygienic_app', 'app.available_slots(uuid,uuid,date,date,uuid)', 'EXECUTE') THEN
    RAISE EXCEPTION 'dedicated Rust API role lost required application access';
  END IF;

  -- A clinical type determines clinical scope; the applicant cannot downgrade it.
  PERFORM set_config('app.user_id', '00000000-0000-0000-0000-00000000000a', true);
  PERFORM set_config('app.role', 'shopper', true);

  INSERT INTO app.specialists (
    user_id, slug, display_name, specialist_type, scope_flag, status,
    consult_modes, register_name, register_number, licence_doc_key
  ) VALUES (
    '00000000-0000-0000-0000-00000000000a',
    'scope-guard-clinician',
    'Scope Guard Clinician',
    'dentist',
    'advisor',
    'approved',
    ARRAY['chat']::app.consult_mode[],
    NULL, NULL, NULL
  )
  RETURNING id INTO v_specialist;

  IF NOT EXISTS (
    SELECT 1 FROM app.specialists
    WHERE id = v_specialist
      AND status = 'pending_review'
      AND scope_flag = 'clinical'
      AND verified_by IS NULL
      AND verified_at IS NULL
  ) THEN
    RAISE EXCEPTION 'clinical type did not derive a pending clinical scope';
  END IF;

  -- Even an administrator cannot approve a clinical profile without registration evidence.
  PERFORM set_config('app.role', 'ops_admin', true);
  BEGIN
    UPDATE app.specialists
       SET status = 'approved',
           verified_by = '00000000-0000-0000-0000-00000000000a',
           verified_at = now()
     WHERE id = v_specialist;
  EXCEPTION WHEN check_violation THEN
    v_blocked := true;
  END;

  IF NOT v_blocked THEN
    RAISE EXCEPTION 'clinical profile was approved without registration evidence';
  END IF;

  -- Evidence alone is insufficient until a reviewer also assigns care scope.
  UPDATE app.specialists
     SET register_name = 'Synthetic registration authority',
         register_number = 'TEST-REG-001'
   WHERE id = v_specialist;

  v_blocked := false;
  BEGIN
    UPDATE app.specialists
       SET status = 'approved',
           verified_by = '00000000-0000-0000-0000-00000000000a',
           verified_at = now()
     WHERE id = v_specialist;
  EXCEPTION WHEN check_violation THEN
    v_blocked := true;
  END;

  IF NOT v_blocked THEN
    RAISE EXCEPTION 'clinical profile was approved without reviewer-assigned categories';
  END IF;

  SELECT id INTO v_category
  FROM app.categories
  WHERE is_active AND allows_consultation
  ORDER BY sort_order
  LIMIT 1;

  IF v_category IS NULL THEN
    RAISE EXCEPTION 'fixture requires at least one consultation-enabled category';
  END IF;

  INSERT INTO app.specialist_categories (specialist_id, category_id, approved_by)
  VALUES (v_specialist, v_category, '00000000-0000-0000-0000-00000000000a');

  UPDATE app.specialists
     SET status = 'approved',
         verified_by = '00000000-0000-0000-0000-00000000000a',
         verified_at = now()
   WHERE id = v_specialist;

  IF NOT EXISTS (
    SELECT 1 FROM app.specialists
    WHERE id = v_specialist AND status = 'approved' AND scope_flag = 'clinical'
  ) THEN
    RAISE EXCEPTION 'validly evidenced and scoped clinical specialist could not be approved';
  END IF;

  -- An approved professional cannot self-reclassify the profession attached to
  -- the reviewed credential and category scope.
  PERFORM set_config('app.role', 'shopper', true);
  v_blocked := false;
  BEGIN
    UPDATE app.specialists
       SET specialist_type = 'hygiene_advisor'
     WHERE id = v_specialist;
  EXCEPTION WHEN insufficient_privilege THEN
    v_blocked := true;
  END;

  IF NOT v_blocked THEN
    RAISE EXCEPTION 'a clinical specialist could self-reclassify as a non-clinical advisor';
  END IF;

  -- Correcting a credential is allowed, but immediately invalidates the prior
  -- clinical approval and returns the profile to review.
  UPDATE app.specialists
     SET licence_doc_key = 'vendor-docs/test/clinical-licence-updated.pdf'
   WHERE id = v_specialist;

  IF NOT EXISTS (
    SELECT 1
    FROM app.specialists
    WHERE id = v_specialist
      AND status = 'pending_review'
      AND verified_by IS NULL
      AND verified_at IS NULL
  ) THEN
    RAISE EXCEPTION 'changing clinical credential evidence did not return the profile to review';
  END IF;

  -- Overlapping weekly and date-specific windows must be merged, not double-counted.
  PERFORM set_config('app.role', 'system', true);
  INSERT INTO app.specialists (
    user_id, slug, display_name, specialist_type, scope_flag, status,
    consult_modes, commission_bps
  ) VALUES (
    '00000000-0000-0000-0000-00000000000b',
    'availability-range-merge',
    'Availability Range Merge',
    'hygiene_advisor',
    'advisor',
    'approved',
    ARRAY['chat']::app.consult_mode[],
    1500
  )
  RETURNING id INTO v_specialist;

  INSERT INTO app.consult_services (
    specialist_id, title, mode, duration_min, price_ugx, is_free, is_active
  ) VALUES (
    v_specialist, 'Synthetic availability test', 'chat', 30, 0, true, true
  )
  RETURNING id INTO v_service;

  INSERT INTO app.availability_rules (specialist_id, weekday, start_minute, end_minute)
  VALUES (v_specialist, EXTRACT(ISODOW FROM v_day)::smallint - 1, 600, 720);

  INSERT INTO app.availability_exceptions (
    specialist_id, on_date, is_available, start_minute, end_minute
  ) VALUES (v_specialist, v_day, true, 630, 690);

  SELECT count(*) INTO v_slots
  FROM app.available_slots(v_specialist, v_service, v_day, v_day, NULL);

  IF v_slots <> 4 THEN
    RAISE EXCEPTION 'overlapping availability windows should yield four unique half-hour slots, got %', v_slots;
  END IF;
END
$$;

ROLLBACK;
