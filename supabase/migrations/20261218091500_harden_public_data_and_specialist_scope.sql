BEGIN;

-- The Rust API is the sole application data boundary. Public and authenticated
-- browser clients use the Rust API, not direct PostgREST table access.
-- Keep RLS policies in place as defence in depth for the dedicated runtime role.
-- No browser role may query application tables/views directly. The Rust API
-- uses hygienic_app. Only narrow column reads needed by Storage RLS remain below.
REVOKE ALL PRIVILEGES ON ALL TABLES IN SCHEMA app FROM anon, authenticated;
REVOKE ALL PRIVILEGES ON ALL SEQUENCES IN SCHEMA app FROM anon, authenticated;

-- Storage policies need to confirm that an authenticated user participates in
-- a booking and that a vendor's stock is still pending/rejected. These columns
-- are deliberately the entire direct-table read surface for browser roles.
GRANT SELECT (id, client_user_id, specialist_id, status)
  ON app.bookings TO authenticated;
GRANT SELECT (id, status)
  ON app.vendors TO authenticated;

-- Do not expose application RPCs directly through PostgREST. Storage policies
-- retain only the identity/ownership helpers they invoke.
REVOKE ALL PRIVILEGES ON ALL FUNCTIONS IN SCHEMA app FROM anon, authenticated;
GRANT EXECUTE ON FUNCTION
  app.current_user_id(),
  app.current_role_name(),
  app.current_vendor_id(),
  app.current_specialist_id(),
  app.current_agent_id(),
  app.is_admin(),
  app.is_system(),
  app.is_order_rider(uuid)
TO authenticated;

-- Slot generation is also served through the Rust API, which validates
-- specialist visibility and booking eligibility before returning results.
REVOKE EXECUTE ON FUNCTION app.available_slots(uuid, uuid, date, date)
FROM anon, authenticated;

-- The dedicated API role needs to manage the approved category scope assigned
-- by platform reviewers. The table's existing RLS policy remains admin-only.
GRANT SELECT, INSERT, DELETE ON TABLE app.specialist_categories TO hygienic_app;

-- Derive specialist scope from the declared professional type. Applicants may
-- provide their type and evidence, but cannot self-assign a clinical/educator flag.
CREATE OR REPLACE FUNCTION app.protect_specialist_verification()
RETURNS trigger
LANGUAGE plpgsql
SET search_path = pg_catalog, app, pg_temp
AS $$
BEGIN
  IF NOT (app.is_admin() OR app.is_system()) THEN
    IF TG_OP = 'INSERT' THEN
      NEW.status := 'pending_review';
      NEW.verified_by := NULL;
      NEW.verified_at := NULL;
      NEW.review_note := NULL;
      NEW.scope_flag := CASE NEW.specialist_type
        WHEN 'dentist' THEN 'clinical'
        WHEN 'dental_hygienist' THEN 'clinical'
        WHEN 'gynaecologist' THEN 'clinical'
        WHEN 'midwife' THEN 'clinical'
        WHEN 'nurse' THEN 'clinical'
        WHEN 'dermatologist' THEN 'clinical'
        WHEN 'optometrist' THEN 'clinical'
        WHEN 'audiologist' THEN 'clinical'
        WHEN 'ent_nurse' THEN 'clinical'
        WHEN 'pharmacist' THEN 'clinical'
        WHEN 'nutritionist' THEN 'clinical'
        WHEN 'physiotherapist' THEN 'clinical'
        WHEN 'occupational_therapist' THEN 'clinical'
        WHEN 'trichologist' THEN 'clinical_adjacent'
        WHEN 'continence_advisor' THEN 'clinical_adjacent'
        WHEN 'menstrual_health_educator' THEN 'educator'
        WHEN 'sexual_health_educator' THEN 'educator'
        WHEN 'wellbeing_counsellor' THEN 'counsellor'
        WHEN 'hygiene_advisor' THEN 'advisor'
        ELSE 'advisor'
      END;
      NEW.commission_bps := 1500;
    ELSE
      IF NEW.specialist_type IS DISTINCT FROM OLD.specialist_type
         OR NEW.status IS DISTINCT FROM OLD.status
         OR NEW.verified_by IS DISTINCT FROM OLD.verified_by
         OR NEW.verified_at IS DISTINCT FROM OLD.verified_at
         OR NEW.scope_flag IS DISTINCT FROM OLD.scope_flag
         OR NEW.commission_bps IS DISTINCT FROM OLD.commission_bps
         OR NEW.payout_phone_e164 IS DISTINCT FROM OLD.payout_phone_e164
         OR NEW.payout_network IS DISTINCT FROM OLD.payout_network THEN
        RAISE EXCEPTION 'verification, scope, commission and payout fields are admin-controlled'
          USING ERRCODE = '42501';
      END IF;

      -- Changing submitted clinical credential evidence invalidates the old
      -- approval. The specialist may correct the evidence, but it must be
      -- reviewed again before clinical services become bookable.
      IF OLD.status = 'approved'
         AND OLD.scope_flag = 'clinical'
         AND (
           NEW.register_name IS DISTINCT FROM OLD.register_name
           OR NEW.register_number IS DISTINCT FROM OLD.register_number
           OR NEW.register_expires_on IS DISTINCT FROM OLD.register_expires_on
           OR NEW.licence_doc_key IS DISTINCT FROM OLD.licence_doc_key
           OR NEW.id_doc_key IS DISTINCT FROM OLD.id_doc_key
           OR NEW.indemnity_doc_key IS DISTINCT FROM OLD.indemnity_doc_key
           OR NEW.safeguarding_doc_key IS DISTINCT FROM OLD.safeguarding_doc_key
         ) THEN
        NEW.status := 'pending_review';
        NEW.verified_by := NULL;
        NEW.verified_at := NULL;
        NEW.review_note := 'Clinical credential evidence changed; reviewer approval required again.';
      END IF;
    END IF;
  END IF;

  -- A clinical specialist can be approved after a reviewer verifies current,
  -- attributable registration details against an appropriate authority. A
  -- document attachment is additional evidence where the category requires it;
  -- a missing expiry date is allowed only when the registration genuinely does not expire.
  IF (app.is_admin() OR app.is_system())
     AND NEW.status = 'approved'
     AND NEW.scope_flag = 'clinical'
     AND (
       NULLIF(btrim(NEW.register_name), '') IS NULL
       OR NULLIF(btrim(NEW.register_number), '') IS NULL
       OR (NEW.register_expires_on IS NOT NULL AND NEW.register_expires_on < CURRENT_DATE)
       OR NEW.verified_by IS NULL
       OR NEW.verified_at IS NULL
       OR NOT EXISTS (
         SELECT 1
         FROM app.specialist_categories sc
         JOIN app.categories cat ON cat.id = sc.category_id
         WHERE sc.specialist_id = NEW.id
           AND sc.approved_by IS NOT NULL
           AND cat.is_active
           AND cat.allows_consultation
       )
     ) THEN
    RAISE EXCEPTION 'clinical specialists require reviewed, current registration evidence before approval'
      USING ERRCODE = '23514';
  END IF;

  RETURN NEW;
END
$$;

-- Correct any previously misclassified applications whose type determines
-- their scope. Migration-owned system context is required because the trigger
-- correctly prevents ordinary applicants from editing this field.
SELECT set_config('app.role', 'system', true);
UPDATE app.specialists
SET scope_flag = CASE specialist_type
  WHEN 'dentist' THEN 'clinical'
  WHEN 'dental_hygienist' THEN 'clinical'
  WHEN 'gynaecologist' THEN 'clinical'
  WHEN 'midwife' THEN 'clinical'
  WHEN 'nurse' THEN 'clinical'
  WHEN 'dermatologist' THEN 'clinical'
  WHEN 'optometrist' THEN 'clinical'
  WHEN 'audiologist' THEN 'clinical'
  WHEN 'ent_nurse' THEN 'clinical'
  WHEN 'pharmacist' THEN 'clinical'
  WHEN 'nutritionist' THEN 'clinical'
  WHEN 'physiotherapist' THEN 'clinical'
  WHEN 'occupational_therapist' THEN 'clinical'
  WHEN 'trichologist' THEN 'clinical_adjacent'
  WHEN 'continence_advisor' THEN 'clinical_adjacent'
  WHEN 'menstrual_health_educator' THEN 'educator'
  WHEN 'sexual_health_educator' THEN 'educator'
  WHEN 'wellbeing_counsellor' THEN 'counsellor'
  WHEN 'hygiene_advisor' THEN 'advisor'
  ELSE 'advisor'
END;

-- Any previously approved profile newly classified as clinical must be
-- re-reviewed if its current registration evidence or approved category scope
-- does not meet the new requirements. Preserve the profile and its history.
UPDATE app.specialists s
SET status = 'pending_review',
    verified_by = NULL,
    verified_at = NULL,
    review_note = COALESCE(
      NULLIF(s.review_note, ''),
      'Clinical scope review required: confirm current registration evidence and approved care categories.'
    )
WHERE s.scope_flag = 'clinical'
  AND s.status = 'approved'
  AND (
    NULLIF(btrim(s.register_name), '') IS NULL
    OR NULLIF(btrim(s.register_number), '') IS NULL
    OR (s.register_expires_on IS NOT NULL AND s.register_expires_on < CURRENT_DATE)
    OR NOT EXISTS (
      SELECT 1
      FROM app.specialist_categories sc
      JOIN app.categories cat ON cat.id = sc.category_id
      WHERE sc.specialist_id = s.id
        AND sc.approved_by IS NOT NULL
        AND cat.is_active
        AND cat.allows_consultation
    )
  );

SELECT set_config('app.role', '', true);

-- Rebuild overlapping recurring and date-specific availability windows into
-- disjoint continuous ranges before generating slots. This prevents duplicate
-- slots when a one-off available window overlaps a weekly schedule.
CREATE OR REPLACE FUNCTION app.available_slots(
  p_specialist_id uuid,
  p_service_id uuid,
  p_from date,
  p_to date,
  p_category_id uuid
)
RETURNS TABLE(slot_start timestamptz, slot_end timestamptz)
LANGUAGE plpgsql
STABLE
SECURITY DEFINER
SET search_path = pg_catalog, app, pg_temp
AS $$
DECLARE
  v_duration int;
  v_tz text := 'Africa/Kampala';
  v_day date;
  r record;
  v_cursor timestamptz;
  v_end timestamptz;
  v_min_notice int := (
    SELECT (value::text)::int
    FROM app.platform_settings
    WHERE key = 'booking_min_notice_minutes'
  );
  v_horizon int := (
    SELECT (value::text)::int
    FROM app.platform_settings
    WHERE key = 'booking_horizon_days'
  );
BEGIN
  IF p_to < p_from OR p_to - p_from > v_horizon THEN
    RAISE EXCEPTION 'range exceeds booking horizon' USING ERRCODE = '22023';
  END IF;

  SELECT duration_min INTO v_duration
  FROM app.consult_services
  WHERE id = p_service_id
    AND specialist_id = p_specialist_id
    AND is_active;

  IF v_duration IS NULL THEN
    RETURN;
  END IF;

  IF NOT EXISTS (
    SELECT 1
    FROM app.specialists s
    WHERE s.id = p_specialist_id
      AND s.status = 'approved'
      AND s.deleted_at IS NULL
      AND (
        s.scope_flag <> 'clinical'
        OR (
          NULLIF(btrim(s.register_name), '') IS NOT NULL
          AND NULLIF(btrim(s.register_number), '') IS NOT NULL
          AND (s.register_expires_on IS NULL OR s.register_expires_on >= CURRENT_DATE)
          AND s.verified_by IS NOT NULL
          AND s.verified_at IS NOT NULL
          AND p_category_id IS NOT NULL
          AND EXISTS (
            SELECT 1
            FROM app.specialist_categories sc
            JOIN app.categories c ON c.id = sc.category_id
            WHERE sc.specialist_id = s.id
              AND sc.category_id = p_category_id
              AND sc.approved_by IS NOT NULL
              AND c.is_active
              AND c.allows_consultation
          )
        )
      )
  ) THEN
    RETURN;
  END IF;

  IF p_category_id IS NOT NULL AND NOT EXISTS (
    SELECT 1
    FROM app.categories
    WHERE id = p_category_id AND is_active AND allows_consultation
  ) THEN
    RETURN;
  END IF;

  FOR v_day IN
    SELECT generate_series(p_from, p_to, interval '1 day')::date
  LOOP
    -- A full-day block overrides both recurring and date-specific windows.
    IF EXISTS (
      SELECT 1
      FROM app.availability_exceptions e
      WHERE e.specialist_id = p_specialist_id
        AND e.on_date = v_day
        AND NOT e.is_available
        AND e.start_minute IS NULL
    ) THEN
      CONTINUE;
    END IF;

    -- range_agg merges overlapping and adjacent minute ranges. Iterating the
    -- resulting multirange emits each candidate slot exactly once.
    FOR r IN
      SELECT lower(window_range)::int AS start_minute,
             upper(window_range)::int AS end_minute
      FROM unnest((
        SELECT range_agg(int4range(w.start_minute, w.end_minute, '[)'))
        FROM (
          SELECT ar.start_minute::int, ar.end_minute::int
          FROM app.availability_rules ar
          WHERE ar.specialist_id = p_specialist_id
            AND ar.weekday = EXTRACT(ISODOW FROM v_day)::int - 1
          UNION ALL
          SELECT e.start_minute::int, e.end_minute::int
          FROM app.availability_exceptions e
          WHERE e.specialist_id = p_specialist_id
            AND e.on_date = v_day
            AND e.is_available
            AND e.start_minute IS NOT NULL
        ) w
      )) AS merged(window_range)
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
               AND tstzrange(b.scheduled_start, b.scheduled_end)
                   && tstzrange(v_cursor, v_cursor + make_interval(mins => v_duration))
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
                 (v_day::timestamp + make_interval(mins => e.end_minute)) AT TIME ZONE v_tz
               ) && tstzrange(v_cursor, v_cursor + make_interval(mins => v_duration))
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
END
$$;

DROP FUNCTION IF EXISTS app.available_slots(uuid, uuid, date, date);
REVOKE ALL PRIVILEGES ON FUNCTION app.available_slots(uuid, uuid, date, date, uuid)
FROM PUBLIC, anon, authenticated;
GRANT EXECUTE ON FUNCTION app.available_slots(uuid, uuid, date, date, uuid)
TO hygienic_app;

-- Keep the row-level policy as a second line of defence if a future handler
-- writes bookings without first calling the current Rust service validation.
DROP POLICY IF EXISTS bookings_client_insert ON app.bookings;
CREATE POLICY bookings_client_insert ON app.bookings
FOR INSERT
WITH CHECK (
  (
    client_user_id = app.current_user_id()
    AND EXISTS (
      SELECT 1
      FROM app.specialists s
      JOIN app.consult_services cs ON cs.specialist_id = s.id
      WHERE s.id = bookings.specialist_id
        AND s.status = 'approved'
        AND s.deleted_at IS NULL
        AND cs.id = bookings.service_id
        AND cs.is_active
        AND (
          bookings.category_id IS NULL
          OR EXISTS (
            SELECT 1
            FROM app.categories selected_category
            WHERE selected_category.id = bookings.category_id
              AND selected_category.is_active
              AND selected_category.allows_consultation
          )
        )
        AND (
          s.scope_flag <> 'clinical'
          OR (
            NULLIF(btrim(s.register_name), '') IS NOT NULL
            AND NULLIF(btrim(s.register_number), '') IS NOT NULL
            AND (s.register_expires_on IS NULL OR s.register_expires_on >= CURRENT_DATE)
            AND s.verified_by IS NOT NULL
            AND s.verified_at IS NOT NULL
            AND bookings.category_id IS NOT NULL
            AND EXISTS (
              SELECT 1
              FROM app.specialist_categories sc
              JOIN app.categories cat ON cat.id = sc.category_id
              WHERE sc.specialist_id = s.id
                AND sc.category_id = bookings.category_id
                AND sc.approved_by IS NOT NULL
                AND cat.is_active
                AND cat.allows_consultation
            )
          )
        )
      )
  )
  OR app.is_system()
);

COMMIT;
