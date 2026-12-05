-- Protect frozen quote terms and make checkout reservation revalidate price atomically.
-- This is additive; applied Part 1 and Part 2 migrations are left unchanged.

DROP FUNCTION app.reserve_checkout_stock(uuid, uuid, integer);

CREATE OR REPLACE FUNCTION app.reserve_checkout_stock(
  p_order_id uuid,
  p_variant_id uuid,
  p_qty integer,
  p_expected_price_ugx bigint
) RETURNS void
LANGUAGE plpgsql
SECURITY DEFINER
SET search_path = pg_catalog, app, pg_temp
AS $$
DECLARE
  v_order app.orders%ROWTYPE;
  v_line app.order_items%ROWTYPE;
BEGIN
  IF p_qty < 1 OR p_qty > 50 OR p_expected_price_ugx < 100
     OR app.current_user_id() IS NULL THEN
    RAISE EXCEPTION 'invalid checkout stock reservation request' USING ERRCODE = '42501';
  END IF;

  SELECT * INTO v_order
  FROM app.orders
  WHERE id = p_order_id
    AND user_id = app.current_user_id()
    AND status = 'pending_payment';

  IF NOT FOUND THEN
    RAISE EXCEPTION 'order is not owned by the authenticated user' USING ERRCODE = '42501';
  END IF;

  SELECT * INTO v_line
  FROM app.order_items
  WHERE order_id = p_order_id
    AND variant_id = p_variant_id
    AND qty = p_qty
    AND unit_price_ugx = p_expected_price_ugx
    AND vendor_id = v_order.vendor_id;

  IF NOT FOUND THEN
    RAISE EXCEPTION 'stock reservation does not match the frozen order line' USING ERRCODE = '42501';
  END IF;

  -- The row update takes the lock and checks price/stock in the same statement.
  UPDATE app.product_variants
     SET reserved_qty = reserved_qty + p_qty
   WHERE id = p_variant_id
     AND vendor_id = v_order.vendor_id
     AND price_ugx = p_expected_price_ugx
     AND stock_qty - reserved_qty >= p_qty;

  IF NOT FOUND THEN
    RAISE EXCEPTION 'stock or price changed before reservation' USING ERRCODE = '23514';
  END IF;
END;
$$;

REVOKE ALL ON FUNCTION app.reserve_checkout_stock(uuid, uuid, integer, bigint)
  FROM PUBLIC, anon, authenticated, service_role, hygienic_worker;
GRANT EXECUTE ON FUNCTION app.reserve_checkout_stock(uuid, uuid, integer, bigint)
  TO hygienic_app;

CREATE OR REPLACE FUNCTION app.protect_quote_snapshot()
RETURNS trigger
LANGUAGE plpgsql
SET search_path = pg_catalog, app, pg_temp
AS $$
BEGIN
  IF app.is_admin() OR app.is_system() THEN
    RETURN NEW;
  END IF;

  IF TG_OP = 'INSERT' THEN
    IF NEW.user_id IS DISTINCT FROM app.current_user_id()
       OR NEW.requires_human_confirmation IS DISTINCT FROM true
       OR NOT EXISTS (
         SELECT 1 FROM app.carts c
         WHERE c.id = NEW.cart_id AND c.user_id = NEW.user_id AND c.agent_id IS NULL
       )
       OR NOT EXISTS (
         SELECT 1 FROM app.addresses a
         WHERE a.id = NEW.address_id AND a.user_id = NEW.user_id
       ) THEN
      RAISE EXCEPTION 'quote must belong to the authenticated shopper and their cart/address'
        USING ERRCODE = '42501';
    END IF;
    RETURN NEW;
  END IF;

  -- The only first transition allowed to a shopper is open -> confirmed.
  IF OLD.status = 'open'
     AND NEW.status = 'confirmed'
     AND OLD.confirmed_by_user_at IS NULL
     AND NEW.confirmed_by_user_at IS NOT NULL
     AND (to_jsonb(NEW) - ARRAY['status', 'confirmed_by_user_at'])
         = (to_jsonb(OLD) - ARRAY['status', 'confirmed_by_user_at']) THEN
    RETURN NEW;
  END IF;

  -- Checkout may consume a confirmed quote and attach its own shopper-owned orders.
  IF OLD.status = 'confirmed'
     AND NEW.status = 'consumed'
     AND OLD.consumed_order_ids = ARRAY[]::uuid[]
     AND cardinality(NEW.consumed_order_ids) > 0
     AND (to_jsonb(NEW) - ARRAY['status', 'consumed_order_ids'])
         = (to_jsonb(OLD) - ARRAY['status', 'consumed_order_ids'])
     AND NOT EXISTS (
       SELECT 1
       FROM unnest(NEW.consumed_order_ids) AS consumed(order_id)
       WHERE NOT EXISTS (
         SELECT 1 FROM app.orders o
         WHERE o.id = consumed.order_id AND o.user_id = NEW.user_id
       )
     ) THEN
    RETURN NEW;
  END IF;

  RAISE EXCEPTION 'quote snapshot is immutable; only confirmation and checkout consumption are allowed'
    USING ERRCODE = '42501';
END;
$$;

DROP TRIGGER IF EXISTS quotes_snapshot_guard ON app.quotes;
CREATE TRIGGER quotes_snapshot_guard
  BEFORE INSERT OR UPDATE ON app.quotes
  FOR EACH ROW EXECUTE FUNCTION app.protect_quote_snapshot();

REVOKE ALL ON FUNCTION app.protect_quote_snapshot() FROM PUBLIC, anon;
GRANT EXECUTE ON FUNCTION app.protect_quote_snapshot() TO hygienic_app, authenticated, service_role;
