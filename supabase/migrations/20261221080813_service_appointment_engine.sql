-- Kampala-first appointment engine for ordinary service offerings.
-- Clinical consultations continue to use app.bookings and their encrypted encounter workflow.
-- This domain stores operational reservation metadata only; it never stores clinical notes.

ALTER TABLE app.service_offerings
  ADD COLUMN booking_confirmation_mode text NOT NULL DEFAULT 'provider_approval'
    CHECK (booking_confirmation_mode IN ('instant', 'provider_approval'));

ALTER TABLE app.service_offerings
  ADD CONSTRAINT service_offerings_provider_id_id_key UNIQUE (provider_id, id);

ALTER TABLE app.notifications
  ADD COLUMN reminder_for_start timestamptz;

CREATE INDEX notifications_appointment_reminder_idx
  ON app.notifications (reminder_for_start, next_attempt_at)
  WHERE status = 'queued'
    AND template IN ('service_appointment_reminder_24h', 'service_appointment_reminder_1h');

CREATE TYPE app.service_appointment_status AS ENUM (
  'requested', 'confirmed', 'checked_in', 'in_progress',
  'completed', 'cancelled', 'declined', 'no_show'
);

CREATE TABLE app.service_offering_availability_rules (
  id                    uuid PRIMARY KEY DEFAULT gen_random_uuid(),
  provider_id           uuid NOT NULL,
  offering_id           uuid NOT NULL,
  member_user_id        uuid NOT NULL,
  weekday               smallint NOT NULL CHECK (weekday BETWEEN 0 AND 6),
  start_minute          smallint NOT NULL CHECK (start_minute BETWEEN 0 AND 1439),
  end_minute            smallint NOT NULL CHECK (end_minute BETWEEN 1 AND 1440),
  slot_interval_minutes smallint NOT NULL DEFAULT 15
    CHECK (slot_interval_minutes BETWEEN 5 AND 180),
  created_at            timestamptz NOT NULL DEFAULT now(),
  updated_at            timestamptz NOT NULL DEFAULT now(),
  CHECK (end_minute > start_minute),
  FOREIGN KEY (provider_id, offering_id)
    REFERENCES app.service_offerings(provider_id, id) ON DELETE CASCADE,
  FOREIGN KEY (provider_id, member_user_id)
    REFERENCES app.service_provider_members(provider_id, user_id) ON DELETE CASCADE,
  UNIQUE (provider_id, offering_id, member_user_id, weekday, start_minute)
);

CREATE INDEX service_offering_availability_lookup_idx
  ON app.service_offering_availability_rules
    (offering_id, weekday, member_user_id, start_minute);

ALTER TABLE app.service_offering_availability_rules
  ADD CONSTRAINT service_offering_availability_rules_no_overlap
  EXCLUDE USING gist (
    provider_id WITH =,
    offering_id WITH =,
    member_user_id WITH =,
    weekday WITH =,
    int4range(start_minute::integer, end_minute::integer, '[)') WITH &&
  );

CREATE TRIGGER service_offering_availability_rules_touch
  BEFORE UPDATE ON app.service_offering_availability_rules
  FOR EACH ROW EXECUTE FUNCTION app.touch_updated_at();

CREATE TABLE app.service_offering_availability_exceptions (
  id                    uuid PRIMARY KEY DEFAULT gen_random_uuid(),
  provider_id           uuid NOT NULL,
  offering_id           uuid NOT NULL,
  member_user_id        uuid NOT NULL,
  on_date               date NOT NULL,
  is_available          boolean NOT NULL,
  start_minute          smallint CHECK (start_minute BETWEEN 0 AND 1439),
  end_minute            smallint CHECK (end_minute BETWEEN 1 AND 1440),
  slot_interval_minutes smallint NOT NULL DEFAULT 15
    CHECK (slot_interval_minutes BETWEEN 5 AND 180),
  reason                text CHECK (char_length(reason) <= 200),
  created_at            timestamptz NOT NULL DEFAULT now(),
  CHECK ((start_minute IS NULL) = (end_minute IS NULL)),
  CHECK (start_minute IS NULL OR end_minute > start_minute),
  CHECK (NOT is_available OR start_minute IS NOT NULL),
  FOREIGN KEY (provider_id, offering_id)
    REFERENCES app.service_offerings(provider_id, id) ON DELETE CASCADE,
  FOREIGN KEY (provider_id, member_user_id)
    REFERENCES app.service_provider_members(provider_id, user_id) ON DELETE CASCADE
);

CREATE INDEX service_offering_availability_exceptions_lookup_idx
  ON app.service_offering_availability_exceptions
    (offering_id, member_user_id, on_date);

CREATE TABLE app.service_appointment_reservations (
  id                       uuid PRIMARY KEY DEFAULT gen_random_uuid(),
  booking_number           text NOT NULL UNIQUE
    CHECK (booking_number ~ '^SVC-[0-9A-F]{8}$'),
  customer_user_id         uuid NOT NULL REFERENCES app.profiles(id),
  provider_id              uuid NOT NULL,
  offering_id              uuid NOT NULL,
  location_id              uuid NOT NULL,
  location_name_snapshot   text NOT NULL CHECK (char_length(location_name_snapshot) BETWEEN 2 AND 100),
  address_line_snapshot    text NOT NULL CHECK (char_length(address_line_snapshot) BETWEEN 3 AND 300),
  area_snapshot            text CHECK (char_length(area_snapshot) <= 100),
  assigned_member_user_id  uuid NOT NULL,
  offering_title_snapshot  text NOT NULL CHECK (char_length(offering_title_snapshot) BETWEEN 2 AND 140),
  delivery_mode_snapshot   app.service_delivery_mode NOT NULL,
  duration_minutes         integer NOT NULL CHECK (duration_minutes BETWEEN 5 AND 600),
  price_ugx                bigint NOT NULL CHECK (price_ugx BETWEEN 0 AND 50000000),
  is_free                  boolean NOT NULL,
  scheduled_start          timestamptz NOT NULL,
  scheduled_end            timestamptz NOT NULL,
  status                   app.service_appointment_status NOT NULL DEFAULT 'requested',
  version                  integer NOT NULL DEFAULT 1 CHECK (version > 0),
  cancel_reason_code       text CHECK (
    cancel_reason_code IN (
      'customer_cancelled', 'provider_unavailable', 'schedule_conflict',
      'rescheduled', 'other'
    )
  ),
  rescheduled_to_id        uuid REFERENCES app.service_appointment_reservations(id),
  requested_at             timestamptz NOT NULL DEFAULT now(),
  confirmed_at             timestamptz,
  checked_in_at            timestamptz,
  started_at               timestamptz,
  completed_at             timestamptz,
  cancelled_at             timestamptz,
  created_at               timestamptz NOT NULL DEFAULT now(),
  updated_at               timestamptz NOT NULL DEFAULT now(),
  CHECK (scheduled_end > scheduled_start),
  CHECK ((is_free AND price_ugx = 0) OR (NOT is_free AND price_ugx >= 1000)),
  FOREIGN KEY (provider_id, offering_id)
    REFERENCES app.service_offerings(provider_id, id) ON DELETE RESTRICT,
  FOREIGN KEY (provider_id, location_id)
    REFERENCES app.service_provider_locations(provider_id, id) ON DELETE RESTRICT,
  FOREIGN KEY (provider_id, assigned_member_user_id)
    REFERENCES app.service_provider_members(provider_id, user_id) ON DELETE RESTRICT
);

CREATE INDEX service_appointment_customer_idx
  ON app.service_appointment_reservations(customer_user_id, scheduled_start DESC);
CREATE INDEX service_appointment_provider_idx
  ON app.service_appointment_reservations(provider_id, scheduled_start, status);
CREATE INDEX service_appointment_member_idx
  ON app.service_appointment_reservations(assigned_member_user_id, scheduled_start)
  WHERE status IN ('requested', 'confirmed', 'checked_in', 'in_progress');

-- A provider member cannot be assigned to overlapping appointments, even across
-- multiple offerings or provider organisations.
ALTER TABLE app.service_appointment_reservations
  ADD CONSTRAINT service_appointments_member_no_overlap
  EXCLUDE USING gist (
    assigned_member_user_id WITH =,
    tstzrange(scheduled_start, scheduled_end, '[)') WITH &&
  )
  WHERE (status IN ('requested', 'confirmed', 'checked_in', 'in_progress'));

-- The pilot is Kampala-only. Appointment offers cannot be published at a non-Kampala
-- location; old consultation mirrors retain their legacy booking path.
CREATE OR REPLACE FUNCTION app.guard_kampala_appointment_offering() RETURNS trigger
LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, app, pg_temp AS $$
BEGIN
  IF NEW.source_consult_service_id IS NULL
     AND NEW.publication_status = 'published'
     AND NOT EXISTS (
       SELECT 1
         FROM app.service_provider_locations l
        WHERE l.provider_id = NEW.provider_id
          AND l.id = NEW.location_id
          AND l.is_active
          AND l.country_code = 'UG'
          AND lower(trim(COALESCE(l.district, ''))) = 'kampala'
     ) THEN
    RAISE EXCEPTION 'new Services & Experiences offerings are currently available in Kampala only'
      USING ERRCODE = '23514';
  END IF;
  RETURN NEW;
END $$;

CREATE TRIGGER service_offerings_kampala_pilot_guard
  BEFORE INSERT OR UPDATE OF offering_kind, publication_status, location_id, provider_id
  ON app.service_offerings
  FOR EACH ROW EXECUTE FUNCTION app.guard_kampala_appointment_offering();

ALTER TABLE app.service_offering_availability_rules ENABLE ROW LEVEL SECURITY;
ALTER TABLE app.service_offering_availability_rules FORCE ROW LEVEL SECURITY;
ALTER TABLE app.service_offering_availability_exceptions ENABLE ROW LEVEL SECURITY;
ALTER TABLE app.service_offering_availability_exceptions FORCE ROW LEVEL SECURITY;
ALTER TABLE app.service_appointment_reservations ENABLE ROW LEVEL SECURITY;
ALTER TABLE app.service_appointment_reservations FORCE ROW LEVEL SECURITY;

CREATE POLICY service_offering_availability_rules_provider_manage
  ON app.service_offering_availability_rules FOR ALL
  USING (
    app.can_manage_service_provider(provider_id)
    OR member_user_id = app.current_user_id()
  )
  WITH CHECK (
    app.can_manage_service_provider(provider_id)
    OR member_user_id = app.current_user_id()
  );

CREATE POLICY service_offering_availability_exceptions_provider_manage
  ON app.service_offering_availability_exceptions FOR ALL
  USING (
    app.can_manage_service_provider(provider_id)
    OR member_user_id = app.current_user_id()
  )
  WITH CHECK (
    app.can_manage_service_provider(provider_id)
    OR member_user_id = app.current_user_id()
  );

CREATE POLICY service_appointment_reservations_read
  ON app.service_appointment_reservations FOR SELECT
  USING (
    customer_user_id = app.current_user_id()
    OR app.is_service_provider_member(provider_id)
    OR app.is_admin()
    OR app.is_system()
  );

CREATE POLICY service_appointment_reservations_create
  ON app.service_appointment_reservations FOR INSERT
  WITH CHECK (
    customer_user_id = app.current_user_id()
    OR app.is_system()
  );

CREATE POLICY service_appointment_reservations_update
  ON app.service_appointment_reservations FOR UPDATE
  USING (
    customer_user_id = app.current_user_id()
    OR app.is_service_provider_member(provider_id)
    OR app.is_admin()
    OR app.is_system()
  )
  WITH CHECK (
    customer_user_id = app.current_user_id()
    OR app.is_service_provider_member(provider_id)
    OR app.is_admin()
    OR app.is_system()
  );

REVOKE ALL ON
  app.service_offering_availability_rules,
  app.service_offering_availability_exceptions,
  app.service_appointment_reservations
FROM anon, authenticated;

GRANT SELECT, INSERT, UPDATE, DELETE ON
  app.service_offering_availability_rules,
  app.service_offering_availability_exceptions
TO hygienic_app;

GRANT SELECT, INSERT, UPDATE ON app.service_appointment_reservations TO hygienic_app;

-- Workers only need the small operational projection used for generic notices
-- and reminder freshness checks. No clinical content is stored in this table.
GRANT SELECT (
  id, customer_user_id, assigned_member_user_id, provider_id, status, scheduled_start
) ON app.service_appointment_reservations TO hygienic_worker;
GRANT SELECT (id, owner_user_id) ON app.service_providers TO hygienic_worker;

-- Internal slot candidates reveal staff identifiers only to the restricted API role.
CREATE OR REPLACE FUNCTION app.service_offering_slot_candidates(
  p_offering_id uuid,
  p_from date,
  p_to date
)
RETURNS TABLE (
  member_user_id uuid,
  slot_start timestamptz,
  slot_end timestamptz
)
LANGUAGE plpgsql STABLE SECURITY DEFINER
SET search_path = pg_catalog, app, pg_temp AS $$
DECLARE
  v_timezone text;
  v_min_notice integer;
  v_horizon integer;
BEGIN
  SELECT l.timezone
    INTO v_timezone
    FROM app.service_offerings o
    JOIN app.service_providers p ON p.id = o.provider_id
    JOIN app.service_provider_locations l
      ON l.provider_id = o.provider_id AND l.id = o.location_id
   WHERE o.id = p_offering_id
     AND o.offering_kind = 'appointment'
     AND o.source_consult_service_id IS NULL
     AND o.requires_booking
     AND o.publication_status = 'published'
     AND p.status = 'approved'
     AND p.deleted_at IS NULL
     AND l.is_active
     AND l.country_code = 'UG'
     AND lower(trim(COALESCE(l.district, ''))) = 'kampala';

  IF v_timezone IS NULL THEN
    RETURN;
  END IF;

  SELECT COALESCE(
    (SELECT (value::text)::integer FROM app.platform_settings
      WHERE key = 'booking_min_notice_minutes'),
    60
  ) INTO v_min_notice;

  SELECT COALESCE(
    (SELECT (value::text)::integer FROM app.platform_settings
      WHERE key = 'booking_horizon_days'),
    30
  ) INTO v_horizon;

  IF p_from IS NULL OR p_to IS NULL OR p_to < p_from
     OR p_to - p_from > LEAST(v_horizon, 30)
     OR p_to > (now() AT TIME ZONE v_timezone)::date + v_horizon THEN
    RAISE EXCEPTION 'slot range must be within the booking horizon and no longer than 30 days'
      USING ERRCODE = '22023';
  END IF;

  RETURN QUERY
  WITH offering AS (
    SELECT o.id, o.provider_id, o.duration_minutes, l.timezone
      FROM app.service_offerings o
      JOIN app.service_providers p ON p.id = o.provider_id
      JOIN app.service_provider_locations l
        ON l.provider_id = o.provider_id AND l.id = o.location_id
     WHERE o.id = p_offering_id
       AND o.offering_kind = 'appointment'
       AND o.source_consult_service_id IS NULL
       AND o.requires_booking
       AND o.publication_status = 'published'
       AND p.status = 'approved'
       AND p.deleted_at IS NULL
       AND l.is_active
       AND l.country_code = 'UG'
       AND lower(trim(COALESCE(l.district, ''))) = 'kampala'
  ),
  dates AS (
    SELECT generate_series(p_from, p_to, interval '1 day')::date AS on_date
  ),
  weekly_windows AS (
    SELECT r.member_user_id, d.on_date, r.start_minute, r.end_minute,
           r.slot_interval_minutes
      FROM offering o
      JOIN app.service_offering_availability_rules r
        ON r.provider_id = o.provider_id AND r.offering_id = o.id
      JOIN app.service_provider_members m
        ON m.provider_id = r.provider_id
       AND m.user_id = r.member_user_id
       AND m.status = 'active'
      CROSS JOIN dates d
     WHERE r.weekday = EXTRACT(ISODOW FROM d.on_date)::integer - 1
  ),
  extra_windows AS (
    SELECT e.member_user_id, e.on_date, e.start_minute, e.end_minute,
           e.slot_interval_minutes
      FROM offering o
      JOIN app.service_offering_availability_exceptions e
        ON e.provider_id = o.provider_id AND e.offering_id = o.id
      JOIN app.service_provider_members m
        ON m.provider_id = e.provider_id
       AND m.user_id = e.member_user_id
       AND m.status = 'active'
     WHERE e.on_date BETWEEN p_from AND p_to
       AND e.is_available
       AND e.start_minute IS NOT NULL
       AND e.end_minute IS NOT NULL
  ),
  windows AS (
    SELECT * FROM weekly_windows
    UNION ALL
    SELECT * FROM extra_windows
  ),
  candidates AS (
    SELECT w.member_user_id, w.on_date, o.timezone,
           ((w.on_date::timestamp + make_interval(mins => g.minute)) AT TIME ZONE o.timezone) AS starts_at,
           ((w.on_date::timestamp + make_interval(mins => g.minute + o.duration_minutes)) AT TIME ZONE o.timezone) AS ends_at
      FROM windows w
      CROSS JOIN offering o
      CROSS JOIN LATERAL generate_series(
        w.start_minute::integer,
        (w.end_minute - o.duration_minutes)::integer,
        w.slot_interval_minutes::integer
      ) AS g(minute)
  )
  SELECT c.member_user_id, c.starts_at, c.ends_at
    FROM candidates c
   WHERE c.starts_at >= now() + make_interval(mins => v_min_notice)
     AND NOT EXISTS (
       SELECT 1
         FROM app.service_offering_availability_exceptions e
        WHERE e.offering_id = p_offering_id
          AND e.member_user_id = c.member_user_id
          AND e.on_date = c.on_date
          AND NOT e.is_available
          AND e.start_minute IS NULL
     )
     AND NOT EXISTS (
       SELECT 1
         FROM app.service_offering_availability_exceptions e
        WHERE e.offering_id = p_offering_id
          AND e.member_user_id = c.member_user_id
          AND e.on_date = c.on_date
          AND NOT e.is_available
          AND e.start_minute IS NOT NULL
          AND tstzrange(
                (c.on_date::timestamp + make_interval(mins => e.start_minute)) AT TIME ZONE c.timezone,
                (c.on_date::timestamp + make_interval(mins => e.end_minute)) AT TIME ZONE c.timezone,
                '[)'
              ) && tstzrange(c.starts_at, c.ends_at, '[)')
     )
     AND NOT EXISTS (
       SELECT 1
         FROM app.service_appointment_reservations r
        WHERE r.assigned_member_user_id = c.member_user_id
          AND r.status IN ('requested', 'confirmed', 'checked_in', 'in_progress')
          AND tstzrange(r.scheduled_start, r.scheduled_end, '[)')
              && tstzrange(c.starts_at, c.ends_at, '[)')
     )
     AND NOT EXISTS (
       SELECT 1
         FROM app.bookings b
         JOIN app.specialists s ON s.id = b.specialist_id
        WHERE s.user_id = c.member_user_id
          AND b.status IN ('confirmed', 'in_progress')
          AND tstzrange(b.scheduled_start, b.scheduled_end, '[)')
              && tstzrange(c.starts_at, c.ends_at, '[)')
     );
END $$;

CREATE OR REPLACE FUNCTION app.service_offering_available_slots(
  p_offering_id uuid,
  p_from date,
  p_to date
)
RETURNS TABLE (slot_start timestamptz, slot_end timestamptz)
LANGUAGE sql STABLE SECURITY DEFINER
SET search_path = pg_catalog, app, pg_temp AS $$
  SELECT DISTINCT c.slot_start, c.slot_end
    FROM app.service_offering_slot_candidates(p_offering_id, p_from, p_to) c
   ORDER BY c.slot_start, c.slot_end
   LIMIT 500
$$;

REVOKE ALL ON FUNCTION app.service_offering_slot_candidates(uuid, date, date) FROM PUBLIC, anon, authenticated;
REVOKE ALL ON FUNCTION app.service_offering_available_slots(uuid, date, date) FROM PUBLIC;
GRANT EXECUTE ON FUNCTION app.service_offering_slot_candidates(uuid, date, date) TO hygienic_app;
GRANT EXECUTE ON FUNCTION app.service_offering_available_slots(uuid, date, date) TO anon, authenticated, hygienic_app;

-- Booking is a reservation request or instant confirmation depending on the offer's
-- explicit policy. Payment collection remains separate and is never implied by this insert.
CREATE OR REPLACE FUNCTION app.reserve_service_appointment(
  p_offering_id uuid,
  p_scheduled_start timestamptz
)
RETURNS TABLE (
  reservation_id uuid,
  booking_number text,
  status text,
  scheduled_start timestamptz,
  scheduled_end timestamptz,
  price_ugx bigint,
  is_free boolean,
  offering_title text
)
LANGUAGE plpgsql SECURITY DEFINER
SET search_path = pg_catalog, app, pg_temp AS $$
DECLARE
  v_customer_id uuid := app.current_user_id();
  v_provider_id uuid;
  v_location_id uuid;
  v_location_name text;
  v_address_line text;
  v_area text;
  v_title text;
  v_mode app.service_delivery_mode;
  v_duration integer;
  v_price bigint;
  v_is_free boolean;
  v_confirmation_mode text;
  v_timezone text;
  v_member_user_id uuid;
  v_start_date date;
  v_reservation_id uuid := gen_random_uuid();
  v_booking_number text;
  v_status app.service_appointment_status;
BEGIN
  IF v_customer_id IS NULL THEN
    RAISE EXCEPTION 'authentication is required to reserve an appointment'
      USING ERRCODE = '42501';
  END IF;

  SELECT o.provider_id, o.location_id, l.name, l.address_line, l.area,
         o.title, o.delivery_mode, o.duration_minutes, o.price_ugx, o.is_free,
         o.booking_confirmation_mode, l.timezone
    INTO v_provider_id, v_location_id, v_location_name, v_address_line, v_area,
         v_title, v_mode, v_duration, v_price, v_is_free,
         v_confirmation_mode, v_timezone
    FROM app.service_offerings o
    JOIN app.service_providers p ON p.id = o.provider_id
    JOIN app.service_provider_locations l
      ON l.provider_id = o.provider_id AND l.id = o.location_id
   WHERE o.id = p_offering_id
     AND o.offering_kind = 'appointment'
     AND o.source_consult_service_id IS NULL
     AND o.requires_booking
     AND o.publication_status = 'published'
     AND p.status = 'approved'
     AND p.deleted_at IS NULL
     AND l.is_active
     AND l.country_code = 'UG'
     AND lower(trim(COALESCE(l.district, ''))) = 'kampala'
   FOR SHARE OF o;

  IF NOT FOUND THEN
    RAISE EXCEPTION 'appointment offering is unavailable'
      USING ERRCODE = 'P0002';
  END IF;

  IF p_scheduled_start <= now() THEN
    RAISE EXCEPTION 'appointment time must be in the future'
      USING ERRCODE = '22023';
  END IF;

  v_start_date := (p_scheduled_start AT TIME ZONE v_timezone)::date;

  SELECT c.member_user_id
    INTO v_member_user_id
    FROM app.service_offering_slot_candidates(p_offering_id, v_start_date, v_start_date) c
    JOIN app.service_provider_members m
      ON m.provider_id = v_provider_id
     AND m.user_id = c.member_user_id
     AND m.status = 'active'
   WHERE c.slot_start = p_scheduled_start
   ORDER BY c.member_user_id
   LIMIT 1
   FOR UPDATE OF m SKIP LOCKED;

  IF v_member_user_id IS NULL THEN
    RAISE EXCEPTION 'that appointment time is no longer available'
      USING ERRCODE = '23P01';
  END IF;

  -- Share one advisory lock with the legacy clinical booking path so a person
  -- cannot be booked in both systems at overlapping times.
  PERFORM pg_advisory_xact_lock(
    hashtextextended('hygienic-staff:' || v_member_user_id::text, 0)
  );

  IF EXISTS (
    SELECT 1
      FROM app.bookings b
      JOIN app.specialists s ON s.id = b.specialist_id
     WHERE s.user_id = v_member_user_id
       AND b.status IN ('confirmed', 'in_progress')
       AND tstzrange(b.scheduled_start, b.scheduled_end, '[)')
           && tstzrange(p_scheduled_start,
                        p_scheduled_start + make_interval(mins => v_duration), '[)')
  ) THEN
    RAISE EXCEPTION 'that appointment time conflicts with another professional booking'
      USING ERRCODE = '23P01';
  END IF;

  v_status := CASE
    WHEN v_confirmation_mode = 'instant' THEN 'confirmed'::app.service_appointment_status
    ELSE 'requested'::app.service_appointment_status
  END;
  v_booking_number := 'SVC-' || upper(substr(replace(v_reservation_id::text, '-', ''), 1, 8));

  INSERT INTO app.service_appointment_reservations (
    id, booking_number, customer_user_id, provider_id, offering_id,
    location_id, location_name_snapshot, address_line_snapshot, area_snapshot,
    assigned_member_user_id, offering_title_snapshot, delivery_mode_snapshot,
    duration_minutes, price_ugx, is_free, scheduled_start, scheduled_end,
    status, confirmed_at
  )
  VALUES (
    v_reservation_id, v_booking_number, v_customer_id, v_provider_id,
    p_offering_id, v_location_id, v_location_name, v_address_line, v_area,
    v_member_user_id, v_title, v_mode, v_duration, v_price, v_is_free,
    p_scheduled_start, p_scheduled_start + make_interval(mins => v_duration),
    v_status, CASE WHEN v_status = 'confirmed' THEN now() ELSE NULL END
  );

  RETURN QUERY
  SELECT r.id, r.booking_number, r.status::text, r.scheduled_start,
         r.scheduled_end, r.price_ugx, r.is_free, r.offering_title_snapshot
    FROM app.service_appointment_reservations r
   WHERE r.id = v_reservation_id;
END $$;

REVOKE ALL ON FUNCTION app.reserve_service_appointment(uuid, timestamptz) FROM PUBLIC, anon, authenticated;
GRANT EXECUTE ON FUNCTION app.reserve_service_appointment(uuid, timestamptz) TO hygienic_app;

CREATE OR REPLACE FUNCTION app.guard_service_appointment_reservation() RETURNS trigger
LANGUAGE plpgsql SET search_path = pg_catalog, app, pg_temp AS $$
DECLARE
  v_user_id uuid := app.current_user_id();
  v_is_manager boolean;
  v_is_assigned_member boolean;
BEGIN
  IF TG_OP = 'INSERT' THEN
    IF NEW.customer_user_id IS DISTINCT FROM v_user_id
       AND NOT app.is_system() THEN
      RAISE EXCEPTION 'a customer may only create their own service appointment'
        USING ERRCODE = '42501';
    END IF;
    IF NEW.status NOT IN ('requested', 'confirmed') THEN
      RAISE EXCEPTION 'new service appointments must start as requested or confirmed'
        USING ERRCODE = '23514';
    END IF;
    RETURN NEW;
  END IF;

  IF NEW.id IS DISTINCT FROM OLD.id
     OR NEW.booking_number IS DISTINCT FROM OLD.booking_number
     OR NEW.customer_user_id IS DISTINCT FROM OLD.customer_user_id
     OR NEW.provider_id IS DISTINCT FROM OLD.provider_id
     OR NEW.offering_id IS DISTINCT FROM OLD.offering_id
     OR NEW.location_id IS DISTINCT FROM OLD.location_id
     OR NEW.location_name_snapshot IS DISTINCT FROM OLD.location_name_snapshot
     OR NEW.address_line_snapshot IS DISTINCT FROM OLD.address_line_snapshot
     OR NEW.area_snapshot IS DISTINCT FROM OLD.area_snapshot
     OR NEW.assigned_member_user_id IS DISTINCT FROM OLD.assigned_member_user_id
     OR NEW.offering_title_snapshot IS DISTINCT FROM OLD.offering_title_snapshot
     OR NEW.delivery_mode_snapshot IS DISTINCT FROM OLD.delivery_mode_snapshot
     OR NEW.duration_minutes IS DISTINCT FROM OLD.duration_minutes
     OR NEW.price_ugx IS DISTINCT FROM OLD.price_ugx
     OR NEW.is_free IS DISTINCT FROM OLD.is_free
     OR NEW.scheduled_start IS DISTINCT FROM OLD.scheduled_start
     OR NEW.scheduled_end IS DISTINCT FROM OLD.scheduled_end
     OR NEW.created_at IS DISTINCT FROM OLD.created_at
     OR NEW.requested_at IS DISTINCT FROM OLD.requested_at THEN
    RAISE EXCEPTION 'service appointment details are immutable; use the reschedule operation'
      USING ERRCODE = '42501';
  END IF;

  IF NEW.rescheduled_to_id IS DISTINCT FROM OLD.rescheduled_to_id THEN
    IF OLD.rescheduled_to_id IS NOT NULL
       OR OLD.status <> 'cancelled'
       OR OLD.cancel_reason_code <> 'rescheduled'
       OR (v_user_id IS DISTINCT FROM OLD.customer_user_id
           AND NOT app.can_manage_service_provider(OLD.provider_id)
           AND NOT app.is_system()) THEN
      RAISE EXCEPTION 'reschedule linkage can only be written by the reschedule operation'
        USING ERRCODE = '42501';
    END IF;
  END IF;

  IF NEW.status IS DISTINCT FROM OLD.status THEN
    IF NEW.version IS DISTINCT FROM OLD.version THEN
      RAISE EXCEPTION 'service appointment version is managed by the database'
        USING ERRCODE = '23514';
    END IF;

    v_is_manager := app.can_manage_service_provider(OLD.provider_id);
    v_is_assigned_member := v_user_id IS NOT DISTINCT FROM OLD.assigned_member_user_id;

    IF OLD.status = 'requested' AND NEW.status IN ('confirmed', 'declined') THEN
      IF NOT (v_is_manager OR v_is_assigned_member OR app.is_admin() OR app.is_system()) THEN
        RAISE EXCEPTION 'only the provider team may confirm or decline a request'
          USING ERRCODE = '42501';
      END IF;
    ELSIF OLD.status IN ('requested', 'confirmed') AND NEW.status = 'cancelled' THEN
      IF NOT (v_user_id IS NOT DISTINCT FROM OLD.customer_user_id OR v_is_manager
              OR v_is_assigned_member OR app.is_admin() OR app.is_system()) THEN
        RAISE EXCEPTION 'only the customer or provider team may cancel this appointment'
          USING ERRCODE = '42501';
      END IF;
    ELSIF OLD.status = 'confirmed' AND NEW.status IN ('checked_in', 'no_show') THEN
      IF NOT (v_is_manager OR v_is_assigned_member OR app.is_admin() OR app.is_system()) THEN
        RAISE EXCEPTION 'only the provider team may update attendance'
          USING ERRCODE = '42501';
      END IF;
      IF NEW.status = 'no_show' AND now() < OLD.scheduled_end THEN
        RAISE EXCEPTION 'an appointment can only be marked no-show after its scheduled end'
          USING ERRCODE = '23514';
      END IF;
    ELSIF OLD.status = 'checked_in' AND NEW.status = 'in_progress' THEN
      IF NOT (v_is_manager OR v_is_assigned_member OR app.is_admin() OR app.is_system()) THEN
        RAISE EXCEPTION 'only the provider team may start a service'
          USING ERRCODE = '42501';
      END IF;
    ELSIF OLD.status = 'in_progress' AND NEW.status = 'completed' THEN
      IF NOT (v_is_manager OR v_is_assigned_member OR app.is_admin() OR app.is_system()) THEN
        RAISE EXCEPTION 'only the provider team may complete a service'
          USING ERRCODE = '42501';
      END IF;
    ELSE
      RAISE EXCEPTION 'service appointment transition % -> % is not allowed',
        OLD.status, NEW.status USING ERRCODE = '23514';
    END IF;

    NEW.version := OLD.version + 1;
    NEW.updated_at := now();

    IF NEW.status = 'confirmed' AND NEW.confirmed_at IS NULL THEN
      NEW.confirmed_at := now();
    ELSIF NEW.status = 'checked_in' AND NEW.checked_in_at IS NULL THEN
      NEW.checked_in_at := now();
    ELSIF NEW.status = 'in_progress' AND NEW.started_at IS NULL THEN
      NEW.started_at := now();
    ELSIF NEW.status = 'completed' AND NEW.completed_at IS NULL THEN
      NEW.completed_at := now();
    ELSIF NEW.status = 'cancelled' THEN
      NEW.cancelled_at := now();
      NEW.cancel_reason_code := COALESCE(NEW.cancel_reason_code, 'other');
    END IF;
  ELSIF NEW.cancel_reason_code IS DISTINCT FROM OLD.cancel_reason_code
     AND NOT (
       OLD.status = 'cancelled'
       AND OLD.cancel_reason_code = 'rescheduled'
       AND NEW.cancel_reason_code = OLD.cancel_reason_code
     ) THEN
    RAISE EXCEPTION 'cancellation reason cannot be edited after the status transition'
      USING ERRCODE = '42501';
  END IF;

  RETURN NEW;
END $$;

CREATE TRIGGER service_appointment_reservation_guard
  BEFORE INSERT OR UPDATE ON app.service_appointment_reservations
  FOR EACH ROW EXECUTE FUNCTION app.guard_service_appointment_reservation();

CREATE TRIGGER service_appointment_reservation_touch
  BEFORE UPDATE ON app.service_appointment_reservations
  FOR EACH ROW EXECUTE FUNCTION app.touch_updated_at();

CREATE OR REPLACE FUNCTION app.record_service_appointment_event() RETURNS trigger
LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, app, pg_temp AS $$
DECLARE
  v_before jsonb;
  v_action text;
BEGIN
  IF TG_OP = 'INSERT' THEN
    v_before := NULL;
    v_action := 'service_appointment.created';
  ELSE
    v_before := jsonb_build_object('status', OLD.status::text, 'version', OLD.version);
    v_action := 'service_appointment.status_changed';
  END IF;

  PERFORM app.audit(
    v_action, 'service_appointment', NEW.id,
    v_before,
    jsonb_build_object('status', NEW.status::text, 'version', NEW.version),
    NULL, NULL, NULL
  );

  INSERT INTO app.outbox (topic, aggregate_id, payload, dedupe_key)
  VALUES (
    'service_appointment.status_changed',
    NEW.id,
    jsonb_build_object('reservation_id', NEW.id, 'status', NEW.status::text),
    'service-appointment-status:' || NEW.id::text || ':' || NEW.version::text
  )
  ON CONFLICT (dedupe_key) WHERE dedupe_key IS NOT NULL DO NOTHING;

  RETURN NEW;
END $$;

CREATE TRIGGER service_appointment_reservation_event
  AFTER INSERT OR UPDATE OF status ON app.service_appointment_reservations
  FOR EACH ROW EXECUTE FUNCTION app.record_service_appointment_event();

-- A reschedule cancels the old reservation and creates a linked replacement in
-- one transaction. If the new slot cannot be acquired, the cancellation rolls back.
CREATE OR REPLACE FUNCTION app.reschedule_service_appointment(
  p_reservation_id uuid,
  p_scheduled_start timestamptz,
  p_expected_version integer
)
RETURNS TABLE (
  reservation_id uuid,
  booking_number text,
  status text,
  scheduled_start timestamptz,
  scheduled_end timestamptz,
  price_ugx bigint,
  is_free boolean,
  offering_title text
)
LANGUAGE plpgsql SECURITY DEFINER
SET search_path = pg_catalog, app, pg_temp AS $$
DECLARE
  v_old app.service_appointment_reservations%ROWTYPE;
  v_member_user_id uuid;
  v_location_id uuid;
  v_timezone text;
  v_new_id uuid := gen_random_uuid();
  v_booking_number text;
  v_status app.service_appointment_status;
  v_start_date date;
BEGIN
  SELECT * INTO v_old
    FROM app.service_appointment_reservations
   WHERE id = p_reservation_id
   FOR UPDATE;

  IF NOT FOUND THEN
    RAISE EXCEPTION 'service appointment was not found'
      USING ERRCODE = 'P0002';
  END IF;

  IF app.current_user_id() IS DISTINCT FROM v_old.customer_user_id
     AND NOT app.can_manage_service_provider(v_old.provider_id)
     AND NOT app.is_admin() AND NOT app.is_system() THEN
    RAISE EXCEPTION 'only the customer or provider team may reschedule this appointment'
      USING ERRCODE = '42501';
  END IF;

  IF v_old.version <> p_expected_version
     OR v_old.status NOT IN ('requested', 'confirmed') THEN
    RAISE EXCEPTION 'appointment changed or is no longer reschedulable'
      USING ERRCODE = '40001';
  END IF;

  IF p_scheduled_start <= now() THEN
    RAISE EXCEPTION 'appointment time must be in the future'
      USING ERRCODE = '22023';
  END IF;

  -- Releasing the old row and acquiring the replacement happen in one transaction.
  -- The old immutable commercial snapshot is copied to the new reservation.
  UPDATE app.service_appointment_reservations
     SET status = 'cancelled', cancel_reason_code = 'rescheduled'
   WHERE id = v_old.id;

  SELECT l.id, l.timezone
    INTO v_location_id, v_timezone
    FROM app.service_offerings o
    JOIN app.service_providers p ON p.id = o.provider_id
    JOIN app.service_provider_locations l
      ON l.provider_id = o.provider_id AND l.id = v_old.location_id
   WHERE o.id = v_old.offering_id
     AND o.provider_id = v_old.provider_id
     AND o.location_id = v_old.location_id
     AND o.offering_kind = 'appointment'
     AND o.source_consult_service_id IS NULL
     AND o.requires_booking
     AND o.publication_status = 'published'
     AND p.status = 'approved'
     AND p.deleted_at IS NULL
     AND l.is_active
     AND l.country_code = 'UG'
     AND lower(trim(COALESCE(l.district, ''))) = 'kampala';

  IF v_timezone IS NULL THEN
    RAISE EXCEPTION 'appointment offering is no longer available in Kampala'
      USING ERRCODE = 'P0002';
  END IF;

  v_start_date := (p_scheduled_start AT TIME ZONE v_timezone)::date;

  SELECT c.member_user_id
    INTO v_member_user_id
    FROM app.service_offering_slot_candidates(
      v_old.offering_id, v_start_date, v_start_date
    ) c
    JOIN app.service_provider_members m
      ON m.provider_id = v_old.provider_id
     AND m.user_id = c.member_user_id
     AND m.status = 'active'
   WHERE c.slot_start = p_scheduled_start
   ORDER BY c.member_user_id
   LIMIT 1
   FOR UPDATE OF m SKIP LOCKED;

  IF v_member_user_id IS NULL THEN
    RAISE EXCEPTION 'that appointment time is no longer available'
      USING ERRCODE = '23P01';
  END IF;

  PERFORM pg_advisory_xact_lock(
    hashtextextended('hygienic-staff:' || v_member_user_id::text, 0)
  );

  IF EXISTS (
    SELECT 1
      FROM app.bookings b
      JOIN app.specialists s ON s.id = b.specialist_id
     WHERE s.user_id = v_member_user_id
       AND b.status IN ('confirmed', 'in_progress')
       AND tstzrange(b.scheduled_start, b.scheduled_end, '[)')
           && tstzrange(p_scheduled_start,
                        p_scheduled_start + make_interval(mins => v_old.duration_minutes), '[)')
  ) THEN
    RAISE EXCEPTION 'that appointment time conflicts with another professional booking'
      USING ERRCODE = '23P01';
  END IF;

  v_status := v_old.status;
  v_booking_number := 'SVC-' || upper(substr(replace(v_new_id::text, '-', ''), 1, 8));

  INSERT INTO app.service_appointment_reservations (
    id, booking_number, customer_user_id, provider_id, offering_id,
    location_id, location_name_snapshot, address_line_snapshot, area_snapshot,
    assigned_member_user_id, offering_title_snapshot, delivery_mode_snapshot,
    duration_minutes, price_ugx, is_free, scheduled_start, scheduled_end,
    status, confirmed_at
  )
  VALUES (
    v_new_id, v_booking_number, v_old.customer_user_id, v_old.provider_id,
    v_old.offering_id, v_old.location_id,
    v_old.location_name_snapshot, v_old.address_line_snapshot, v_old.area_snapshot,
    v_member_user_id, v_old.offering_title_snapshot, v_old.delivery_mode_snapshot,
    v_old.duration_minutes, v_old.price_ugx, v_old.is_free,
    p_scheduled_start,
    p_scheduled_start + make_interval(mins => v_old.duration_minutes),
    v_status,
    CASE WHEN v_status = 'confirmed' THEN now() ELSE NULL END
  );

  UPDATE app.service_appointment_reservations
     SET rescheduled_to_id = v_new_id
   WHERE id = v_old.id;

  RETURN QUERY
  SELECT r.id, r.booking_number, r.status::text, r.scheduled_start,
         r.scheduled_end, r.price_ugx, r.is_free, r.offering_title_snapshot
    FROM app.service_appointment_reservations r
   WHERE r.id = v_new_id;
END $$;

REVOKE ALL ON FUNCTION app.reschedule_service_appointment(uuid, timestamptz, integer) FROM PUBLIC, anon, authenticated;
GRANT EXECUTE ON FUNCTION app.reschedule_service_appointment(uuid, timestamptz, integer) TO hygienic_app;

-- Queue opt-in reminders with an immutable scheduled-time snapshot. A cancellation
-- or reschedule makes an old reminder ineligible even if it was already queued.
CREATE OR REPLACE FUNCTION app.enqueue_service_appointment_reminders() RETURNS integer
LANGUAGE plpgsql SECURITY DEFINER
SET search_path = pg_catalog, app, pg_temp AS $$
DECLARE
  v_inserted integer;
BEGIN
  WITH due AS (
    SELECT r.id, r.customer_user_id, r.scheduled_start,
           'service_appointment_reminder_24h'::text AS template
      FROM app.service_appointment_reservations r
     WHERE r.status = 'confirmed'
       AND r.scheduled_start BETWEEN now() + interval '23 hours 55 minutes'
                                 AND now() + interval '24 hours 5 minutes'
    UNION ALL
    SELECT r.id, r.customer_user_id, r.scheduled_start,
           'service_appointment_reminder_1h'::text AS template
      FROM app.service_appointment_reservations r
     WHERE r.status = 'confirmed'
       AND r.scheduled_start BETWEEN now() + interval '55 minutes'
                                 AND now() + interval '65 minutes'
  ),
  channels AS (
    SELECT d.id, d.customer_user_id, d.scheduled_start, d.template, 'sms'::text AS channel
      FROM due d
      JOIN app.notification_preferences p ON p.user_id = d.customer_user_id
     WHERE p.sms_enabled
    UNION ALL
    SELECT d.id, d.customer_user_id, d.scheduled_start, d.template, 'whatsapp'::text AS channel
      FROM due d
      JOIN app.notification_preferences p ON p.user_id = d.customer_user_id
     WHERE p.whatsapp_enabled
  )
  INSERT INTO app.notifications (
    user_id, channel, template, payload, status, next_attempt_at,
    reminder_for_start, idempotency_key
  )
  SELECT c.customer_user_id, c.channel, c.template,
         jsonb_build_object('reservation_id', c.id),
         'queued', now(), c.scheduled_start,
         'service-appointment-reminder:' || c.template || ':' ||
           c.id::text || ':' ||
           to_char(c.scheduled_start AT TIME ZONE 'UTC', 'YYYYMMDDHH24MISS') || ':' ||
           c.channel
    FROM channels c
  ON CONFLICT (idempotency_key) WHERE idempotency_key IS NOT NULL DO NOTHING;

  GET DIAGNOSTICS v_inserted = ROW_COUNT;
  RETURN v_inserted;
END $$;

REVOKE ALL ON FUNCTION app.enqueue_service_appointment_reminders() FROM PUBLIC, anon, authenticated;
GRANT EXECUTE ON FUNCTION app.enqueue_service_appointment_reminders() TO hygienic_worker;


-- Keep the legacy clinical scheduler and the new general-service scheduler in
-- one staff-time lock domain for linked individual providers.
CREATE OR REPLACE FUNCTION app.guard_clinical_booking_service_overlap() RETURNS trigger
LANGUAGE plpgsql SECURITY DEFINER
SET search_path = pg_catalog, app, pg_temp AS $$
DECLARE
  v_staff_user_id uuid;
BEGIN
  IF NEW.status NOT IN ('confirmed', 'in_progress')
     OR NEW.scheduled_start IS NULL OR NEW.scheduled_end IS NULL THEN
    RETURN NEW;
  END IF;

  SELECT s.user_id
    INTO v_staff_user_id
    FROM app.specialists s
   WHERE s.id = NEW.specialist_id;

  IF v_staff_user_id IS NULL THEN
    RETURN NEW;
  END IF;

  PERFORM pg_advisory_xact_lock(
    hashtextextended('hygienic-staff:' || v_staff_user_id::text, 0)
  );

  IF EXISTS (
    SELECT 1
      FROM app.service_appointment_reservations r
     WHERE r.assigned_member_user_id = v_staff_user_id
       AND r.status IN ('requested', 'confirmed', 'checked_in', 'in_progress')
       AND tstzrange(r.scheduled_start, r.scheduled_end, '[)')
           && tstzrange(NEW.scheduled_start, NEW.scheduled_end, '[)')
  ) THEN
    RAISE EXCEPTION 'that clinical consultation conflicts with a service appointment'
      USING ERRCODE = '23P01';
  END IF;

  RETURN NEW;
END $$;

CREATE TRIGGER bookings_service_appointment_overlap_guard
  BEFORE INSERT OR UPDATE OF specialist_id, scheduled_start, scheduled_end, status
  ON app.bookings
  FOR EACH ROW EXECUTE FUNCTION app.guard_clinical_booking_service_overlap();

CREATE OR REPLACE FUNCTION app.available_slots(
  p_specialist_id uuid,
  p_service_id uuid,
  p_from date,
  p_to date
)
RETURNS TABLE (slot_start timestamptz, slot_end timestamptz)
LANGUAGE plpgsql STABLE SECURITY DEFINER
SET search_path = pg_catalog, app, pg_temp AS $$
DECLARE
  v_duration int;
  v_tz text := 'Africa/Kampala';
  v_day date;
  r record;
  v_cursor timestamptz;
  v_end timestamptz;
  v_min_notice int := (
    SELECT (value::text)::int FROM app.platform_settings
     WHERE key = 'booking_min_notice_minutes'
  );
  v_horizon int := (
    SELECT (value::text)::int FROM app.platform_settings
     WHERE key = 'booking_horizon_days'
  );
BEGIN
  IF p_to - p_from > v_horizon THEN
    RAISE EXCEPTION 'range exceeds booking horizon' USING ERRCODE = '22023';
  END IF;

  SELECT duration_min INTO v_duration
    FROM app.consult_services
   WHERE id = p_service_id AND specialist_id = p_specialist_id AND is_active;
  IF v_duration IS NULL THEN RETURN; END IF;

  IF NOT EXISTS (
    SELECT 1 FROM app.specialists
     WHERE id = p_specialist_id AND status = 'approved'
  ) THEN
    RETURN;
  END IF;

  FOR v_day IN
    SELECT generate_series(p_from, p_to, interval '1 day')::date
  LOOP
    IF EXISTS (
      SELECT 1 FROM app.availability_exceptions e
       WHERE e.specialist_id = p_specialist_id
         AND e.on_date = v_day
         AND NOT e.is_available
         AND e.start_minute IS NULL
    ) THEN
      CONTINUE;
    END IF;

    FOR r IN
      SELECT start_minute, end_minute
        FROM app.availability_rules
       WHERE specialist_id = p_specialist_id
         AND weekday = EXTRACT(ISODOW FROM v_day)::int - 1
      UNION ALL
      SELECT start_minute, end_minute
        FROM app.availability_exceptions
       WHERE specialist_id = p_specialist_id
         AND on_date = v_day
         AND is_available
         AND start_minute IS NOT NULL
    LOOP
      v_cursor := (v_day::timestamp + make_interval(mins => r.start_minute)) AT TIME ZONE v_tz;
      v_end := (v_day::timestamp + make_interval(mins => r.end_minute)) AT TIME ZONE v_tz;

      WHILE v_cursor + make_interval(mins => v_duration) <= v_end LOOP
        IF v_cursor >= now() + make_interval(mins => v_min_notice)
           AND NOT EXISTS (
             SELECT 1
               FROM app.bookings b
              WHERE b.specialist_id = p_specialist_id
                AND b.status IN ('confirmed', 'in_progress')
                AND tstzrange(b.scheduled_start, b.scheduled_end, '[)')
                    && tstzrange(v_cursor, v_cursor + make_interval(mins => v_duration), '[)')
           )
           AND NOT EXISTS (
             SELECT 1
               FROM app.service_appointment_reservations r2
               JOIN app.specialists s ON s.user_id = r2.assigned_member_user_id
              WHERE s.id = p_specialist_id
                AND r2.status IN ('requested', 'confirmed', 'checked_in', 'in_progress')
                AND tstzrange(r2.scheduled_start, r2.scheduled_end, '[)')
                    && tstzrange(v_cursor, v_cursor + make_interval(mins => v_duration), '[)')
           )
           AND NOT EXISTS (
             SELECT 1
               FROM app.availability_exceptions e
              WHERE e.specialist_id = p_specialist_id
                AND e.on_date = v_day
                AND NOT e.is_available
                AND e.start_minute IS NOT NULL
                AND tstzrange(
                      (v_day::timestamp + make_interval(mins => e.start_minute)) AT TIME ZONE v_tz,
                      (v_day::timestamp + make_interval(mins => e.end_minute)) AT TIME ZONE v_tz,
                      '[)'
                    ) && tstzrange(v_cursor, v_cursor + make_interval(mins => v_duration), '[)')
           )
        THEN
          slot_start := v_cursor;
          slot_end := v_cursor + make_interval(mins => v_duration);
          RETURN NEXT;
        END IF;

        v_cursor := v_cursor + make_interval(mins => v_duration);
      END LOOP;
    END LOOP;
  END LOOP;
END $$;


CREATE OR REPLACE FUNCTION app.guard_service_provider_location_kampala_scope() RETURNS trigger
LANGUAGE plpgsql SECURITY DEFINER
SET search_path = pg_catalog, app, pg_temp AS $$
BEGIN
  IF (
       NOT NEW.is_active
       OR NEW.country_code <> 'UG'
       OR lower(trim(COALESCE(NEW.district, ''))) <> 'kampala'
     )
     AND EXISTS (
       SELECT 1
         FROM app.service_offerings o
        WHERE o.provider_id = OLD.provider_id
          AND o.location_id = OLD.id
          AND o.source_consult_service_id IS NULL
          AND o.publication_status = 'published'
     ) THEN
    RAISE EXCEPTION 'unpublish Kampala pilot offerings before moving or deactivating this location'
      USING ERRCODE = '23514';
  END IF;

  RETURN NEW;
END $$;

CREATE TRIGGER service_provider_locations_kampala_pilot_guard
  BEFORE UPDATE OF district, country_code, is_active
  ON app.service_provider_locations
  FOR EACH ROW EXECUTE FUNCTION app.guard_service_provider_location_kampala_scope();


CREATE OR REPLACE FUNCTION app.guard_service_offering_location_change_with_reservations() RETURNS trigger
LANGUAGE plpgsql SECURITY DEFINER
SET search_path = pg_catalog, app, pg_temp AS $$
BEGIN
  IF NEW.location_id IS DISTINCT FROM OLD.location_id
     AND EXISTS (
       SELECT 1
         FROM app.service_appointment_reservations r
        WHERE r.offering_id = OLD.id
          AND r.status IN ('requested', 'confirmed', 'checked_in', 'in_progress')
     ) THEN
    RAISE EXCEPTION 'an offering location cannot change while it has active appointments'
      USING ERRCODE = '23514';
  END IF;

  RETURN NEW;
END $$;

CREATE TRIGGER service_offerings_active_appointment_location_guard
  BEFORE UPDATE OF location_id ON app.service_offerings
  FOR EACH ROW EXECUTE FUNCTION app.guard_service_offering_location_change_with_reservations();
