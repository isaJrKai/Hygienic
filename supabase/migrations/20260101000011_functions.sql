-- Public, read-only slot listing for a specialist. SECURITY DEFINER so anonymous users can see
-- availability without reading the underlying rules/exceptions/bookings tables directly.
CREATE OR REPLACE FUNCTION app.available_slots(p_specialist_id uuid, p_service_id uuid, p_from date, p_to date)
RETURNS TABLE (slot_start timestamptz, slot_end timestamptz)
LANGUAGE plpgsql STABLE SECURITY DEFINER SET search_path = app, pg_temp AS $$
DECLARE
  v_duration int;
  v_tz text := 'Africa/Kampala';
  v_day date;
  r record;
  v_cursor timestamptz;
  v_end timestamptz;
  v_min_notice int := (SELECT (value::text)::int FROM app.platform_settings WHERE key = 'booking_min_notice_minutes');
  v_horizon int := (SELECT (value::text)::int FROM app.platform_settings WHERE key = 'booking_horizon_days');
BEGIN
  IF p_to - p_from > v_horizon THEN
    RAISE EXCEPTION 'range exceeds booking horizon' USING ERRCODE = '22023';
  END IF;
  SELECT duration_min INTO v_duration FROM app.consult_services
   WHERE id = p_service_id AND specialist_id = p_specialist_id AND is_active;
  IF v_duration IS NULL THEN RETURN; END IF;
  IF NOT EXISTS (SELECT 1 FROM app.specialists WHERE id = p_specialist_id AND status = 'approved') THEN RETURN; END IF;

  FOR v_day IN SELECT generate_series(p_from, p_to, interval '1 day')::date LOOP
    -- blocked whole day?
    IF EXISTS (SELECT 1 FROM app.availability_exceptions e
                WHERE e.specialist_id = p_specialist_id AND e.on_date = v_day
                  AND NOT e.is_available AND e.start_minute IS NULL) THEN
      CONTINUE;
    END IF;
    FOR r IN
      SELECT start_minute, end_minute FROM app.availability_rules
       WHERE specialist_id = p_specialist_id AND weekday = EXTRACT(ISODOW FROM v_day)::int - 1
      UNION ALL
      SELECT start_minute, end_minute FROM app.availability_exceptions
       WHERE specialist_id = p_specialist_id AND on_date = v_day AND is_available AND start_minute IS NOT NULL
    LOOP
      v_cursor := (v_day::timestamp + make_interval(mins => r.start_minute)) AT TIME ZONE v_tz;
      v_end    := (v_day::timestamp + make_interval(mins => r.end_minute))   AT TIME ZONE v_tz;
      WHILE v_cursor + make_interval(mins => v_duration) <= v_end LOOP
        IF v_cursor >= now() + make_interval(mins => v_min_notice)
           AND NOT EXISTS (
             SELECT 1 FROM app.bookings b
              WHERE b.specialist_id = p_specialist_id
                AND b.status IN ('confirmed','in_progress')
                AND tstzrange(b.scheduled_start, b.scheduled_end) && tstzrange(v_cursor, v_cursor + make_interval(mins => v_duration)))
           AND NOT EXISTS (
             SELECT 1 FROM app.availability_exceptions e
              WHERE e.specialist_id = p_specialist_id AND e.on_date = v_day AND NOT e.is_available
                AND e.start_minute IS NOT NULL
                AND tstzrange((v_day::timestamp + make_interval(mins => e.start_minute)) AT TIME ZONE v_tz,
                              (v_day::timestamp + make_interval(mins => e.end_minute)) AT TIME ZONE v_tz)
                    && tstzrange(v_cursor, v_cursor + make_interval(mins => v_duration)))
        THEN
          slot_start := v_cursor; slot_end := v_cursor + make_interval(mins => v_duration);
          RETURN NEXT;
        END IF;
        v_cursor := v_cursor + make_interval(mins => v_duration);
      END LOOP;
    END LOOP;
  END LOOP;
END $$;

-- Audited admin read of consultation messages. The only admin path to ciphertext.
CREATE OR REPLACE FUNCTION app.admin_read_consult_messages(p_booking_id uuid, p_reason text)
RETURNS SETOF app.consult_messages
LANGUAGE plpgsql SECURITY DEFINER SET search_path = app, pg_temp AS $$
BEGIN
  IF NOT app.is_admin() THEN
    RAISE EXCEPTION 'admin only' USING ERRCODE = '42501';
  END IF;
  INSERT INTO app.sensitive_access_log (admin_user_id, booking_id, reason, request_id)
  VALUES (app.current_user_id(), p_booking_id, p_reason, NULLIF(current_setting('app.request_id', true), ''));
  PERFORM app.audit('consult.admin_read', 'booking', p_booking_id, NULL, NULL, NULL, NULL, p_reason);
  RETURN QUERY SELECT * FROM app.consult_messages WHERE booking_id = p_booking_id ORDER BY created_at;
END $$;

-- Ledger balance helper.
CREATE OR REPLACE FUNCTION app.vendor_payable_balance(p_vendor_id uuid) RETURNS bigint
LANGUAGE sql STABLE AS $$
  SELECT COALESCE(SUM(CASE WHEN account = 'vendor_payable' THEN amount_ugx ELSE 0 END), 0)
    FROM app.ledger_entries WHERE vendor_id = p_vendor_id
$$;

CREATE OR REPLACE FUNCTION app.specialist_payable_balance(p_specialist_id uuid) RETURNS bigint
LANGUAGE sql STABLE AS $$
  SELECT COALESCE(SUM(CASE WHEN account = 'specialist_payable' THEN amount_ugx ELSE 0 END), 0)
    FROM app.ledger_entries WHERE specialist_id = p_specialist_id
$$;

-- Payout insert guard: requires second approval above threshold; blocks pending destination changes.
CREATE OR REPLACE FUNCTION app.guard_payout() RETURNS trigger
LANGUAGE plpgsql AS $$
DECLARE v_threshold bigint := (SELECT (value::text)::bigint FROM app.platform_settings WHERE key = 'payout_dual_approval_threshold_ugx');
BEGIN
  IF TG_OP = 'INSERT' THEN
    NEW.requires_second_approval := NEW.amount_ugx >= v_threshold;
    IF EXISTS (SELECT 1 FROM app.payout_destination_changes c
                WHERE c.status = 'pending'
                  AND ((NEW.vendor_id IS NOT NULL AND c.vendor_id = NEW.vendor_id)
                    OR (NEW.specialist_id IS NOT NULL AND c.specialist_id = NEW.specialist_id))) THEN
      RAISE EXCEPTION 'payout blocked while destination change is pending' USING ERRCODE = '55000';
    END IF;
  END IF;

  IF NEW.status = 'sent' AND NEW.requires_second_approval
     AND (NEW.approved_by IS NULL OR NEW.second_approved_by IS NULL) THEN
    RAISE EXCEPTION 'two distinct approvals are required before sending this payout'
      USING ERRCODE = '42501';
  END IF;

  RETURN NEW;
END $$;

CREATE TRIGGER payouts_guard
  BEFORE INSERT OR UPDATE OF status, amount_ugx, approved_by, second_approved_by
  ON app.payouts
  FOR EACH ROW EXECUTE FUNCTION app.guard_payout();

-- Reject unsafe agent configurations independently of API validation.
CREATE OR REPLACE FUNCTION app.guard_agent_limits() RETURNS trigger
LANGUAGE plpgsql AS $$
BEGIN
  IF 'order:create' = ANY(NEW.scopes)
     AND NEW.per_order_limit_ugx <= 0 THEN
    RAISE EXCEPTION 'order:create requires a positive per-order limit'
      USING ERRCODE = '23514';
  END IF;

  IF NEW.daily_limit_ugx > 0
     AND NEW.per_order_limit_ugx > NEW.daily_limit_ugx THEN
    RAISE EXCEPTION 'per-order limit cannot exceed daily limit'
      USING ERRCODE = '23514';
  END IF;

  IF NOT NEW.requires_confirmation
     AND (
       NEW.per_order_limit_ugx = 0
       OR NEW.daily_limit_ugx = 0
       OR NEW.per_order_limit_ugx > 200000
     ) THEN
    RAISE EXCEPTION 'unconfirmed agent purchases require bounded limits not exceeding UGX 200,000 per order'
      USING ERRCODE = '23514';
  END IF;

  RETURN NEW;
END $$;

CREATE TRIGGER agents_limit_guard
  BEFORE INSERT OR UPDATE OF scopes, per_order_limit_ugx, daily_limit_ugx, requires_confirmation
  ON app.agents
  FOR EACH ROW EXECUTE FUNCTION app.guard_agent_limits();

-- Current context helpers must be created after their referenced tables exist.
-- These definitions replace the provisional helpers from migration 0001.
CREATE OR REPLACE FUNCTION app.current_role_name() RETURNS text
LANGUAGE sql STABLE SECURITY DEFINER SET search_path = app, pg_temp AS $$
  SELECT COALESCE(
    NULLIF(current_setting('app.role', true), ''),
    (SELECT p.role FROM app.profiles p WHERE p.id = app.current_user_id()),
    'anonymous'
  )
$$;

CREATE OR REPLACE FUNCTION app.current_vendor_id() RETURNS uuid
LANGUAGE sql STABLE SECURITY DEFINER SET search_path = app, pg_temp AS $$
  SELECT COALESCE(
    NULLIF(current_setting('app.vendor_id', true), '')::uuid,
    (
      SELECT vm.vendor_id
      FROM app.vendor_members vm
      WHERE vm.user_id = app.current_user_id()
      ORDER BY vm.created_at
      LIMIT 1
    )
  )
$$;

CREATE OR REPLACE FUNCTION app.current_specialist_id() RETURNS uuid
LANGUAGE sql STABLE SECURITY DEFINER SET search_path = app, pg_temp AS $$
  SELECT COALESCE(
    NULLIF(current_setting('app.specialist_id', true), '')::uuid,
    (
      SELECT s.id
      FROM app.specialists s
      WHERE s.user_id = app.current_user_id()
    )
  )
$$;

CREATE OR REPLACE FUNCTION app.is_admin() RETURNS boolean
LANGUAGE sql STABLE AS $$
  SELECT app.current_role_name() IN ('ops_admin', 'finance_admin', 'super_admin')
$$;

CREATE OR REPLACE FUNCTION app.audit(p_action text,p_entity_type text,p_entity_id uuid,p_before jsonb DEFAULT NULL,p_after jsonb DEFAULT NULL,p_vendor_id uuid DEFAULT NULL,p_specialist_id uuid DEFAULT NULL,p_reason text DEFAULT NULL) RETURNS void LANGUAGE sql AS $$
 INSERT INTO app.audit_log(actor_user_id,actor_role,agent_id,vendor_id,specialist_id,action,entity_type,entity_id,reason,before,after,request_id)
 VALUES(app.current_user_id(),app.current_role_name(),app.current_agent_id(),p_vendor_id,p_specialist_id,p_action,p_entity_type,p_entity_id,p_reason,p_before,p_after,NULLIF(current_setting('app.request_id',true),''))
$$;
ALTER VIEW app.agent_catalogue SET (security_invoker = true);
CREATE OR REPLACE FUNCTION app.is_adult(p_date_of_birth date) RETURNS boolean LANGUAGE sql STABLE PARALLEL SAFE AS $$ SELECT p_date_of_birth IS NOT NULL AND p_date_of_birth <= (CURRENT_DATE - INTERVAL '18 years') $$;
