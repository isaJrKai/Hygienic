-- Part 3 support: transition guards, agent spend accounting, payout period helper,
-- vendor/specialist dashboard views. All objects are additive.

-- ---------------------------------------------------------------------------
-- Order transition guard.
-- Enforces app.order_transitions at the database level and releases reserved
-- stock when an order leaves the pipeline.
-- ---------------------------------------------------------------------------
CREATE OR REPLACE FUNCTION app.guard_order_transition() RETURNS trigger
LANGUAGE plpgsql AS $$
DECLARE
  v_role text := app.current_role_name();
  v_allowed text[];
BEGIN
  IF NEW.status IS NOT DISTINCT FROM OLD.status THEN
    RETURN NEW;
  END IF;

  SELECT allowed_roles INTO v_allowed
  FROM app.order_transitions
  WHERE from_status = OLD.status AND to_status = NEW.status;

  IF v_allowed IS NULL THEN
    RAISE EXCEPTION 'illegal order transition % -> %', OLD.status, NEW.status
      USING ERRCODE = '23514';
  END IF;

  IF NOT (v_role = ANY(v_allowed) OR app.is_system()
          OR v_role IN ('ops_admin','super_admin') AND 'ops_admin' = ANY(v_allowed)) THEN
    RAISE EXCEPTION 'role % may not move an order from % to %', v_role, OLD.status, NEW.status
      USING ERRCODE = '42501';
  END IF;

  -- Optimistic concurrency: callers must send the version they read.
  NEW.version := OLD.version + 1;

  IF NEW.status = 'paid' AND NEW.paid_at IS NULL THEN
    NEW.paid_at := now();
  END IF;
  IF NEW.status = 'delivered' AND NEW.delivered_at IS NULL THEN
    NEW.delivered_at := now();
  END IF;
  IF NEW.status IN ('cancelled','failed') AND NEW.cancelled_at IS NULL THEN
    NEW.cancelled_at := now();
  END IF;

  RETURN NEW;
END $$;

DROP TRIGGER IF EXISTS orders_transition_guard ON app.orders;
CREATE TRIGGER orders_transition_guard
  BEFORE UPDATE OF status ON app.orders
  FOR EACH ROW EXECUTE FUNCTION app.guard_order_transition();

-- Release reserved stock exactly once when an order ends without delivery.
CREATE OR REPLACE FUNCTION app.release_order_reservations() RETURNS trigger
LANGUAGE plpgsql AS $$
DECLARE r record;
BEGIN
  IF NEW.status IN ('cancelled','failed')
     AND OLD.status NOT IN ('cancelled','failed','refunded','delivered') THEN
    FOR r IN SELECT variant_id, vendor_id, qty FROM app.order_items WHERE order_id = NEW.id LOOP
      UPDATE app.product_variants
         SET reserved_qty = GREATEST(reserved_qty - r.qty, 0)
       WHERE id = r.variant_id;

      INSERT INTO app.inventory_movements
        (variant_id, vendor_id, delta, reason, order_id, actor_user_id, note)
      VALUES
        (r.variant_id, r.vendor_id, r.qty, 'cancel_release', NEW.id,
         app.current_user_id(), 'reservation released');
    END LOOP;
  END IF;

  -- On delivery the reservation becomes a real stock decrement.
  IF NEW.status = 'delivered' AND OLD.status <> 'delivered' THEN
    FOR r IN SELECT variant_id, qty FROM app.order_items WHERE order_id = NEW.id LOOP
      UPDATE app.product_variants
         SET stock_qty = GREATEST(stock_qty - r.qty, 0),
             reserved_qty = GREATEST(reserved_qty - r.qty, 0)
       WHERE id = r.variant_id;
    END LOOP;
  END IF;

  RETURN NEW;
END $$;

DROP TRIGGER IF EXISTS orders_release_reservations ON app.orders;
CREATE TRIGGER orders_release_reservations
  AFTER UPDATE OF status ON app.orders
  FOR EACH ROW EXECUTE FUNCTION app.release_order_reservations();

-- ---------------------------------------------------------------------------
-- Booking transition guard.
-- ---------------------------------------------------------------------------
CREATE OR REPLACE FUNCTION app.guard_booking_transition() RETURNS trigger
LANGUAGE plpgsql AS $$
DECLARE
  v_role text := app.current_role_name();
  v_allowed text[];
BEGIN
  IF NEW.status IS NOT DISTINCT FROM OLD.status THEN
    RETURN NEW;
  END IF;

  SELECT allowed_roles INTO v_allowed
  FROM app.booking_transitions
  WHERE from_status = OLD.status AND to_status = NEW.status;

  IF v_allowed IS NULL THEN
    RAISE EXCEPTION 'illegal booking transition % -> %', OLD.status, NEW.status
      USING ERRCODE = '23514';
  END IF;

  IF NOT (v_role = ANY(v_allowed) OR app.is_system()
          OR v_role IN ('ops_admin','super_admin') AND 'ops_admin' = ANY(v_allowed)) THEN
    RAISE EXCEPTION 'role % may not move a booking from % to %', v_role, OLD.status, NEW.status
      USING ERRCODE = '42501';
  END IF;

  NEW.version := OLD.version + 1;

  IF NEW.status = 'confirmed' AND NEW.confirmed_at IS NULL THEN NEW.confirmed_at := now(); END IF;
  IF NEW.status = 'in_progress' AND NEW.started_at IS NULL THEN NEW.started_at := now(); END IF;
  IF NEW.status = 'completed' AND NEW.completed_at IS NULL THEN NEW.completed_at := now(); END IF;
  IF NEW.status IN ('cancelled','failed','no_show') AND NEW.cancelled_at IS NULL THEN
    NEW.cancelled_at := now();
  END IF;

  RETURN NEW;
END $$;

DROP TRIGGER IF EXISTS bookings_transition_guard ON app.bookings;
CREATE TRIGGER bookings_transition_guard
  BEFORE UPDATE OF status ON app.bookings
  FOR EACH ROW EXECUTE FUNCTION app.guard_booking_transition();

-- ---------------------------------------------------------------------------
-- Agent spend accounting. Atomic, enforced regardless of API code.
-- ---------------------------------------------------------------------------
CREATE OR REPLACE FUNCTION app.agent_record_spend(p_agent_id uuid, p_amount_ugx bigint)
RETURNS void
LANGUAGE plpgsql AS $$
DECLARE
  v_daily_limit bigint;
  v_per_order_limit bigint;
  v_spent bigint;
BEGIN
  SELECT daily_limit_ugx, per_order_limit_ugx
    INTO v_daily_limit, v_per_order_limit
  FROM app.agents
  WHERE id = p_agent_id AND status = 'active' AND expires_at > now()
  FOR UPDATE;

  IF p_amount_ugx IS NULL OR p_amount_ugx <= 0 THEN
    RAISE EXCEPTION 'agent spend must be a positive amount' USING ERRCODE = '42501';
  END IF;

  IF v_daily_limit IS NULL THEN
    RAISE EXCEPTION 'agent is not active' USING ERRCODE = '42501';
  END IF;

  IF p_amount_ugx > v_per_order_limit THEN
    RAISE EXCEPTION 'order exceeds agent per-order limit' USING ERRCODE = '42501';
  END IF;

  INSERT INTO app.agent_daily_spend (agent_id, on_date, spent_ugx)
  VALUES (p_agent_id, (now() AT TIME ZONE 'Africa/Kampala')::date, p_amount_ugx)
  ON CONFLICT (agent_id, on_date)
  DO UPDATE SET spent_ugx = app.agent_daily_spend.spent_ugx + EXCLUDED.spent_ugx
  RETURNING spent_ugx INTO v_spent;

  IF v_spent > v_daily_limit THEN
    RAISE EXCEPTION 'order exceeds agent daily limit' USING ERRCODE = '42501';
  END IF;
END $$;

GRANT EXECUTE ON FUNCTION app.agent_record_spend(uuid, bigint) TO hygienic_app, hygienic_worker;

-- ---------------------------------------------------------------------------
-- Payout period helper: unpaid, delivered vendor earnings up to a cut-off.
-- ---------------------------------------------------------------------------
CREATE OR REPLACE FUNCTION app.vendor_unpaid_balance(p_vendor_id uuid, p_until timestamptz)
RETURNS bigint
LANGUAGE sql STABLE AS $$
  SELECT COALESCE(SUM(o.vendor_net_ugx), 0)::bigint
  FROM app.orders o
  WHERE o.vendor_id = p_vendor_id
    AND o.status = 'delivered'
    AND o.delivered_at <= p_until
    AND NOT EXISTS (
      SELECT 1 FROM app.ledger_entries le
      WHERE le.order_id = o.id AND le.account = 'payouts'
    )
$$;

GRANT EXECUTE ON FUNCTION app.vendor_unpaid_balance(uuid, timestamptz)
  TO hygienic_app, hygienic_worker, authenticated;

-- ---------------------------------------------------------------------------
-- Dashboard views. RLS of the base tables still applies.
-- ---------------------------------------------------------------------------
CREATE OR REPLACE VIEW app.vendor_dashboard WITH (security_invoker = true) AS
SELECT
  v.id AS vendor_id,
  v.name,
  v.status,
  (SELECT count(*) FROM app.products p
     WHERE p.vendor_id = v.id AND p.status = 'active' AND p.deleted_at IS NULL) AS active_products,
  (SELECT count(*) FROM app.orders o
     WHERE o.vendor_id = v.id AND o.status IN ('paid','cod_confirmed','packing')) AS orders_to_fulfil,
  (SELECT count(*) FROM app.orders o
     WHERE o.vendor_id = v.id AND o.status = 'out_for_delivery') AS orders_in_transit,
  (SELECT count(*) FROM app.product_variants pv
     WHERE pv.vendor_id = v.id AND pv.is_active
       AND (pv.stock_qty - pv.reserved_qty) <= pv.low_stock_threshold) AS low_stock_variants,
  app.vendor_payable_balance(v.id) AS payable_balance_ugx
FROM app.vendors v;

CREATE OR REPLACE VIEW app.specialist_dashboard WITH (security_invoker = true) AS
SELECT
  s.id AS specialist_id,
  s.display_name,
  s.status,
  (SELECT count(*) FROM app.bookings b
     WHERE b.specialist_id = s.id AND b.status = 'confirmed'
       AND b.scheduled_start >= now()) AS upcoming_bookings,
  (SELECT count(*) FROM app.bookings b
     WHERE b.specialist_id = s.id AND b.status = 'in_progress') AS active_consultations,
  (SELECT count(*) FROM app.bookings b
     WHERE b.specialist_id = s.id AND b.status = 'completed') AS completed_consultations,
  (SELECT COALESCE(avg(r.rating), 0)::numeric(3,2) FROM app.consult_reviews r
     WHERE r.specialist_id = s.id AND r.status = 'published') AS average_rating,
  app.specialist_payable_balance(s.id) AS payable_balance_ugx
FROM app.specialists s;

GRANT SELECT ON app.vendor_dashboard, app.specialist_dashboard
  TO authenticated, hygienic_app;

-- ---------------------------------------------------------------------------
-- Agent token lookup helper used by the API under a system-scoped transaction.
-- ---------------------------------------------------------------------------
CREATE INDEX IF NOT EXISTS agents_client_id_active_idx
  ON app.agents(client_id) WHERE status = 'active';

-- ---------------------------------------------------------------------------
-- Mandatory agent-cart uniqueness (Part 3 spec section 11.2 correction).
-- Required before the agent cart API is used.
-- ---------------------------------------------------------------------------
CREATE UNIQUE INDEX IF NOT EXISTS carts_agent_unique
  ON app.carts(user_id, agent_id)
  WHERE user_id IS NOT NULL AND agent_id IS NOT NULL;
