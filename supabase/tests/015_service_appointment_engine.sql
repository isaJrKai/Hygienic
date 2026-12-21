BEGIN;

DO $appointment_engine$
DECLARE
  v_owner uuid := '00000000-0000-0000-0000-00000000000a';
  v_customer uuid := '00000000-0000-0000-0000-00000000000b';
  v_staff uuid := '00000000-0000-0000-0000-00000000000c';
  v_provider uuid := gen_random_uuid();
  v_kampala_location uuid := gen_random_uuid();
  v_kampala_alt_location uuid := gen_random_uuid();
  v_jinja_location uuid := gen_random_uuid();
  v_offering uuid := gen_random_uuid();
  v_jinja_offering uuid := gen_random_uuid();
  v_reservation uuid;
  v_replacement uuid;
  v_rescheduled_to uuid;
  v_start timestamptz;
  v_next_start timestamptz;
  v_reschedule_start timestamptz;
  v_from date;
  v_to date;
  v_weekday integer;
  v_version integer;
  v_status text;
BEGIN
  -- A normal user can create a provider and becomes its owner.
  PERFORM set_config('app.user_id', v_owner::text, true);
  PERFORM set_config('app.role', 'shopper', true);
  PERFORM set_config('app.vendor_id', '', true);
  PERFORM set_config('app.specialist_id', '', true);

  INSERT INTO app.service_providers (
    id, slug, provider_kind, display_name, owner_user_id
  )
  VALUES (
    v_provider, 'appointment-engine-test', 'organisation',
    'Appointment Engine Test Provider', v_owner
  );

  INSERT INTO app.service_provider_members (
    provider_id, user_id, member_role, status
  )
  VALUES (v_provider, v_owner, 'owner', 'active');

  INSERT INTO app.service_provider_members (
    provider_id, user_id, member_role, status
  )
  VALUES (v_provider, v_staff, 'staff', 'active');

  -- Platform approval is a separate system-controlled operation.
  PERFORM set_config('app.user_id', '', true);
  PERFORM set_config('app.role', 'system', true);
  UPDATE app.service_providers
     SET status = 'approved'
   WHERE id = v_provider;

  PERFORM set_config('app.user_id', v_owner::text, true);
  PERFORM set_config('app.role', 'shopper', true);

  INSERT INTO app.service_provider_locations (
    id, provider_id, slug, name, address_line, area, district,
    country_code, timezone, is_primary
  )
  VALUES (
    v_kampala_location, v_provider, 'kampala-main', 'Kampala Main',
    'Synthetic test location, Kampala', 'Central', 'Kampala',
    'UG', 'Africa/Kampala', true
  );

  INSERT INTO app.service_provider_locations (
    id, provider_id, slug, name, address_line, area, district,
    country_code, timezone, is_primary
  )
  VALUES (
    v_kampala_alt_location, v_provider, 'kampala-second', 'Kampala Second',
    'Another synthetic Kampala address', 'Central', 'Kampala',
    'UG', 'Africa/Kampala', false
  );

  INSERT INTO app.service_provider_locations (
    id, provider_id, slug, name, address_line, area, district,
    country_code, timezone, is_primary
  )
  VALUES (
    v_jinja_location, v_provider, 'jinja-branch', 'Jinja Branch',
    'Synthetic test location, Jinja', 'Eastern', 'Jinja',
    'UG', 'Africa/Kampala', false
  );

  INSERT INTO app.service_offerings (
    id, provider_id, location_id, slug, title, offering_kind,
    delivery_mode, duration_minutes, price_ugx, is_free,
    requires_booking, booking_confirmation_mode, publication_status,
    created_by_user_id
  )
  VALUES (
    v_offering, v_provider, v_kampala_location, 'general-appointment',
    'General appointment', 'appointment', 'in_person', 30, 15000, false,
    true, 'provider_approval', 'draft', v_owner
  );

  UPDATE app.service_offerings
     SET publication_status = 'published'
   WHERE id = v_offering;

  -- The same provider cannot publish a new Services & Experiences offer outside Kampala.
  INSERT INTO app.service_offerings (
    id, provider_id, location_id, slug, title, offering_kind,
    delivery_mode, duration_minutes, price_ugx, is_free,
    requires_booking, booking_confirmation_mode, publication_status,
    created_by_user_id
  )
  VALUES (
    v_jinja_offering, v_provider, v_jinja_location, 'jinja-class',
    'Jinja class', 'class', 'in_person', 60, 10000, false,
    true, 'provider_approval', 'draft', v_owner
  );

  BEGIN
    UPDATE app.service_offerings
       SET publication_status = 'published'
     WHERE id = v_jinja_offering;
    RAISE EXCEPTION 'a new service offering outside Kampala was published';
  EXCEPTION WHEN check_violation THEN
    NULL;
  END;

  IF (SELECT publication_status::text FROM app.service_offerings WHERE id = v_jinja_offering) <> 'draft' THEN
    RAISE EXCEPTION 'the outside-Kampala offering should remain a draft';
  END IF;

  BEGIN
    UPDATE app.service_provider_locations
       SET district = 'Jinja'
     WHERE id = v_kampala_location;
    RAISE EXCEPTION 'a published Kampala service location was moved outside the pilot area';
  EXCEPTION WHEN check_violation THEN
    NULL;
  END;

  IF (SELECT district FROM app.service_provider_locations WHERE id = v_kampala_location) <> 'Kampala' THEN
    RAISE EXCEPTION 'a published service location escaped the Kampala pilot guard';
  END IF;

  -- Give the provider a deterministic weekly schedule in Kampala local time.
  FOR v_weekday IN 0..6 LOOP
    INSERT INTO app.service_offering_availability_rules (
      provider_id, offering_id, member_user_id, weekday,
      start_minute, end_minute, slot_interval_minutes
    )
    VALUES (v_provider, v_offering, v_staff, v_weekday, 0, 1440, 30);
  END LOOP;

  v_from := ((now() + interval '24 hours') AT TIME ZONE 'Africa/Kampala')::date;
  v_to := ((now() + interval '36 hours') AT TIME ZONE 'Africa/Kampala')::date;

  SELECT slot_start
    INTO v_start
    FROM app.service_offering_slot_candidates(v_offering, v_from, v_to)
   WHERE member_user_id = v_staff
     AND slot_start >= now() + interval '24 hours'
     AND slot_start <= now() + interval '36 hours'
   ORDER BY slot_start
   LIMIT 1;

  IF v_start IS NULL THEN
    RAISE EXCEPTION 'the published Kampala appointment should expose staff availability';
  END IF;

  -- Existing clinical appointments occupy the same real person's calendar.
  PERFORM set_config('app.user_id', v_customer::text, true);
  PERFORM set_config('app.role', 'shopper', true);

  INSERT INTO app.bookings (
    id, booking_number, client_user_id, specialist_id, service_id, mode, status,
    scheduled_start, scheduled_end, price_ugx, commission_ugx,
    specialist_net_ugx, payment_method, age_confirmed
  )
  VALUES (
    gen_random_uuid(), 'CON-MNP234', v_customer,
    '50000000-0000-0000-0000-00000000000a',
    '51000000-0000-0000-0000-00000000000a',
    'in_person', 'confirmed', v_start, v_start + interval '30 minutes',
    15000, 2250, 12750, 'mtn_momo', true
  );

  IF EXISTS (
    SELECT 1
      FROM app.service_offering_slot_candidates(v_offering, v_from, v_to) c
     WHERE c.member_user_id = v_staff
       AND c.slot_start = v_start
  ) THEN
    RAISE EXCEPTION 'general service slots must exclude a linked specialist clinical booking';
  END IF;

  BEGIN
    PERFORM * FROM app.reserve_service_appointment(v_offering, v_start);
    RAISE EXCEPTION 'a general appointment was reserved over a clinical consultation';
  EXCEPTION WHEN exclusion_violation THEN
    NULL;
  END;

  -- The next slot is free in both calendars and can be reserved by the customer.
  SELECT slot_start
    INTO v_next_start
    FROM app.service_offering_slot_candidates(v_offering, v_from, v_to)
   WHERE member_user_id = v_staff
     AND slot_start >= v_start + interval '30 minutes'
     AND slot_start <= v_start + interval '3 hours'
   ORDER BY slot_start
   LIMIT 1;

  IF v_next_start IS NULL THEN
    RAISE EXCEPTION 'a second cross-domain-safe appointment slot should remain available';
  END IF;

  SELECT reservation_id
    INTO v_reservation
    FROM app.reserve_service_appointment(v_offering, v_next_start);

  -- Reservation snapshots must preserve the exact address accepted by the customer.
  PERFORM set_config('app.user_id', v_owner::text, true);
  PERFORM set_config('app.role', 'shopper', true);
  UPDATE app.service_provider_locations
     SET name = 'Renamed Kampala Main',
         address_line = 'Updated synthetic Kampala address'
   WHERE id = v_kampala_location;

  IF NOT EXISTS (
    SELECT 1
      FROM app.service_appointment_reservations
     WHERE id = v_reservation
       AND location_name_snapshot = 'Kampala Main'
       AND address_line_snapshot = 'Synthetic test location, Kampala'
       AND area_snapshot = 'Central'
  ) THEN
    RAISE EXCEPTION 'editing the provider location must not rewrite an existing reservation address';
  END IF;

  -- An active reservation prevents silently moving the offering to another branch.
  BEGIN
    UPDATE app.service_offerings
       SET location_id = v_kampala_alt_location
     WHERE id = v_offering;
    RAISE EXCEPTION 'an offering with an active appointment was moved to another location';
  EXCEPTION WHEN check_violation THEN
    NULL;
  END;

  IF (SELECT location_id FROM app.service_offerings WHERE id = v_offering)
       IS DISTINCT FROM v_kampala_location THEN
    RAISE EXCEPTION 'an active appointment offering changed location';
  END IF;

  PERFORM set_config('app.user_id', v_customer::text, true);
  PERFORM set_config('app.role', 'shopper', true);

  -- A clinical booking cannot be inserted over a service appointment reservation.
  BEGIN
    INSERT INTO app.bookings (
      id, booking_number, client_user_id, specialist_id, service_id, mode, status,
      scheduled_start, scheduled_end, price_ugx, commission_ugx,
      specialist_net_ugx, payment_method, age_confirmed
    )
    VALUES (
      gen_random_uuid(), 'CON-XYZ789', v_customer,
      '50000000-0000-0000-0000-00000000000a',
      '51000000-0000-0000-0000-00000000000a',
      'in_person', 'confirmed', v_next_start, v_next_start + interval '30 minutes',
      15000, 2250, 12750, 'mtn_momo', true
    );
    RAISE EXCEPTION 'a clinical consultation was inserted over a service appointment';
  EXCEPTION WHEN exclusion_violation THEN
    NULL;
  END;

  PERFORM set_config('app.user_id', '', true);
  PERFORM set_config('app.role', 'system', true);
  INSERT INTO app.availability_rules (
    specialist_id, weekday, start_minute, end_minute, timezone
  )
  VALUES (
    '50000000-0000-0000-0000-00000000000a',
    EXTRACT(ISODOW FROM (v_next_start AT TIME ZONE 'Africa/Kampala')::date)::integer - 1,
    0, 1440, 'Africa/Kampala'
  );
  PERFORM set_config('app.user_id', v_customer::text, true);
  PERFORM set_config('app.role', 'shopper', true);

  IF EXISTS (
    SELECT 1
      FROM app.available_slots(
        '50000000-0000-0000-0000-00000000000a',
        '51000000-0000-0000-0000-00000000000a',
        v_from,
        v_to
      ) s
     WHERE s.slot_start = v_next_start
  ) THEN
    RAISE EXCEPTION 'clinical availability must exclude a generic service reservation';
  END IF;

  -- Provider-approval offers start as requested.

  SELECT status::text, version
    INTO v_status, v_version
    FROM app.service_appointment_reservations
   WHERE id = v_reservation;

  IF v_status <> 'requested' OR v_version <> 1 THEN
    RAISE EXCEPTION 'provider-approval appointments must start as requested at version one';
  END IF;

  -- Repeating the same slot cannot create a second reservation.
  BEGIN
    PERFORM * FROM app.reserve_service_appointment(v_offering, v_next_start);
    RAISE EXCEPTION 'the same staff slot was reserved twice';
  EXCEPTION WHEN exclusion_violation THEN
    NULL;
  END;

  -- Customers cannot approve their own pending request.
  BEGIN
    UPDATE app.service_appointment_reservations
       SET status = 'confirmed'
     WHERE id = v_reservation;
    RAISE EXCEPTION 'a customer approved their own appointment';
  EXCEPTION WHEN insufficient_privilege THEN
    NULL;
  END;

  PERFORM set_config('app.user_id', v_owner::text, true);
  PERFORM set_config('app.role', 'shopper', true);
  UPDATE app.service_appointment_reservations
     SET status = 'confirmed'
   WHERE id = v_reservation AND version = 1;

  SELECT version INTO v_version
    FROM app.service_appointment_reservations
   WHERE id = v_reservation;

  IF v_version <> 2 THEN
    RAISE EXCEPTION 'provider confirmation must increment the reservation version';
  END IF;

  BEGIN
    UPDATE app.service_appointment_reservations
       SET status = 'no_show'
     WHERE id = v_reservation;
    RAISE EXCEPTION 'a provider marked an appointment no-show before its scheduled end';
  EXCEPTION WHEN check_violation THEN
    NULL;
  END;

  -- A later catalogue price change must not rewrite the customer's accepted price.
  UPDATE app.service_offerings
     SET price_ugx = 20000
   WHERE id = v_offering;

  -- Find a third cross-domain-safe slot and reschedule transactionally.
  SELECT slot_start
    INTO v_reschedule_start
    FROM app.service_offering_slot_candidates(v_offering, v_from, v_to)
   WHERE member_user_id = v_staff
     AND slot_start >= v_next_start + interval '30 minutes'
     AND slot_start <= v_next_start + interval '3 hours'
   ORDER BY slot_start
   LIMIT 1;

  IF v_reschedule_start IS NULL THEN
    RAISE EXCEPTION 'a third appointment slot should remain available for rescheduling';
  END IF;

  PERFORM set_config('app.user_id', v_customer::text, true);
  PERFORM set_config('app.role', 'shopper', true);

  SELECT reservation_id
    INTO v_replacement
    FROM app.reschedule_service_appointment(v_reservation, v_reschedule_start, 2);

  SELECT status::text, rescheduled_to_id
    INTO v_status, v_rescheduled_to
    FROM app.service_appointment_reservations
   WHERE id = v_reservation;

  IF v_status <> 'cancelled' OR v_rescheduled_to IS DISTINCT FROM v_replacement THEN
    RAISE EXCEPTION 'rescheduling must cancel and link the previous reservation';
  END IF;

  SELECT status::text, version
    INTO v_status, v_version
    FROM app.service_appointment_reservations
   WHERE id = v_replacement;

  IF v_status <> 'confirmed' OR v_version <> 1 THEN
    RAISE EXCEPTION 'rescheduling a confirmed appointment must retain confirmation';
  END IF;

  IF (SELECT price_ugx FROM app.service_appointment_reservations WHERE id = v_replacement) <> 15000 THEN
    RAISE EXCEPTION 'rescheduling must preserve the customer''s original price snapshot';
  END IF;

  IF NOT EXISTS (
    SELECT 1
      FROM app.service_appointment_reservations
     WHERE id = v_replacement
       AND location_id = v_kampala_location
       AND location_name_snapshot = 'Kampala Main'
       AND address_line_snapshot = 'Synthetic test location, Kampala'
       AND area_snapshot = 'Central'
  ) THEN
    RAISE EXCEPTION 'rescheduling must preserve the original location snapshot';
  END IF;

  PERFORM set_config('app.user_id', v_owner::text, true);
  PERFORM set_config('app.role', 'shopper', true);

  UPDATE app.service_appointment_reservations
     SET status = 'checked_in'
   WHERE id = v_replacement AND version = 1;
  UPDATE app.service_appointment_reservations
     SET status = 'in_progress'
   WHERE id = v_replacement AND version = 2;
  UPDATE app.service_appointment_reservations
     SET status = 'completed'
   WHERE id = v_replacement AND version = 3;

  SELECT status::text INTO v_status
    FROM app.service_appointment_reservations
   WHERE id = v_replacement;

  IF v_status <> 'completed' THEN
    RAISE EXCEPTION 'the appointment lifecycle should reach completed';
  END IF;

  -- The creation and transition statements above also exercise the audit and
  -- transactional-outbox triggers: a failed audit/outbox write would abort them.
END
$appointment_engine$;

ROLLBACK;
