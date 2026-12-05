-- Privileged checkout operations stay behind narrow SECURITY DEFINER functions.
-- Shopper RLS and table grants remain unchanged.

CREATE OR REPLACE FUNCTION app.reserve_checkout_stock(
  p_order_id uuid,
  p_variant_id uuid,
  p_qty integer
) RETURNS void
LANGUAGE plpgsql
SECURITY DEFINER
SET search_path = pg_catalog, app, pg_temp
AS $$
DECLARE
  v_order app.orders%ROWTYPE;
  v_line app.order_items%ROWTYPE;
BEGIN
  IF p_qty < 1 OR p_qty > 50 OR app.current_user_id() IS NULL THEN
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
    AND vendor_id = v_order.vendor_id;

  IF NOT FOUND THEN
    RAISE EXCEPTION 'stock reservation does not match an order line' USING ERRCODE = '42501';
  END IF;

  UPDATE app.product_variants
     SET reserved_qty = reserved_qty + p_qty
   WHERE id = p_variant_id
     AND vendor_id = v_order.vendor_id
     AND stock_qty - reserved_qty >= p_qty;

  IF NOT FOUND THEN
    RAISE EXCEPTION 'stock changed before it could be reserved' USING ERRCODE = '23514';
  END IF;
END;
$$;

CREATE OR REPLACE FUNCTION app.record_checkout_order(p_order_id uuid)
RETURNS void
LANGUAGE plpgsql
SECURITY DEFINER
SET search_path = pg_catalog, app, pg_temp
AS $$
DECLARE
  v_order app.orders%ROWTYPE;
BEGIN
  IF app.current_user_id() IS NULL THEN
    RAISE EXCEPTION 'authenticated user context is required' USING ERRCODE = '42501';
  END IF;

  SELECT * INTO v_order
  FROM app.orders
  WHERE id = p_order_id
    AND user_id = app.current_user_id()
    AND status = 'pending_payment';

  IF NOT FOUND OR NOT EXISTS (SELECT 1 FROM app.order_items WHERE order_id = p_order_id) THEN
    RAISE EXCEPTION 'order is not eligible for checkout event recording' USING ERRCODE = '42501';
  END IF;

  INSERT INTO app.audit_log
    (actor_user_id, actor_role, agent_id, vendor_id, action, entity_type, entity_id, after, request_id)
  VALUES
    (app.current_user_id(), app.current_role_name(), app.current_agent_id(), v_order.vendor_id,
     'order.created', 'order', v_order.id,
     jsonb_build_object('total_ugx', v_order.total_ugx, 'payment_method', v_order.payment_method),
     NULLIF(current_setting('app.request_id', true), ''));

  INSERT INTO app.outbox (topic, aggregate_id, payload)
  VALUES (
    'order.created',
    v_order.id,
    jsonb_build_object('order_id', v_order.id, 'vendor_id', v_order.vendor_id, 'user_id', v_order.user_id)
  );
END;
$$;

CREATE OR REPLACE FUNCTION app.create_checkout_payment(
  p_order_id uuid,
  p_provider text,
  p_our_ref text,
  p_payer_phone_e164 text,
  p_status text
) RETURNS uuid
LANGUAGE plpgsql
SECURITY DEFINER
SET search_path = pg_catalog, app, pg_temp
AS $$
DECLARE
  v_order app.orders%ROWTYPE;
  v_payment_id uuid := gen_random_uuid();
  v_expected_provider text;
  v_expected_status text;
BEGIN
  IF app.current_user_id() IS NULL THEN
    RAISE EXCEPTION 'authenticated user context is required' USING ERRCODE = '42501';
  END IF;

  SELECT * INTO v_order
  FROM app.orders
  WHERE id = p_order_id
    AND user_id = app.current_user_id()
    AND status = 'pending_payment';

  IF NOT FOUND THEN
    RAISE EXCEPTION 'order is not owned by the authenticated user' USING ERRCODE = '42501';
  END IF;

  v_expected_provider := CASE v_order.payment_method
    WHEN 'mtn_momo' THEN 'mtn_momo'
    WHEN 'airtel_money' THEN 'airtel_money'
    WHEN 'cash_on_delivery' THEN 'cash'
    ELSE NULL
  END;
  v_expected_status := CASE v_expected_provider
    WHEN 'cash' THEN 'pending'
    ELSE 'initiated'
  END;

  IF p_provider IS DISTINCT FROM v_expected_provider
     OR p_status IS DISTINCT FROM v_expected_status
     OR p_our_ref !~ '^PAY-[A-HJ-NP-Z2-9]{12}$'
     OR p_payer_phone_e164 !~ '^\+256[0-9]{9}$' THEN
    RAISE EXCEPTION 'payment initiation parameters do not match the order' USING ERRCODE = '42501';
  END IF;

  INSERT INTO app.payments
    (id, order_id, provider, our_ref, payer_phone_e164, amount_ugx, status)
  VALUES
    (v_payment_id, v_order.id, p_provider, p_our_ref, p_payer_phone_e164, v_order.total_ugx, p_status);

  IF p_provider <> 'cash' THEN
    INSERT INTO app.outbox (topic, aggregate_id, payload)
    VALUES (
      'payment.initiate',
      v_payment_id,
      jsonb_build_object('payment_id', v_payment_id, 'order_id', v_order.id, 'provider', p_provider)
    );
  END IF;

  RETURN v_payment_id;
END;
$$;

REVOKE ALL ON FUNCTION app.reserve_checkout_stock(uuid, uuid, integer) FROM PUBLIC, anon, authenticated, service_role, hygienic_worker;
REVOKE ALL ON FUNCTION app.record_checkout_order(uuid) FROM PUBLIC, anon, authenticated, service_role, hygienic_worker;
REVOKE ALL ON FUNCTION app.create_checkout_payment(uuid, text, text, text, text) FROM PUBLIC, anon, authenticated, service_role, hygienic_worker;
GRANT EXECUTE ON FUNCTION app.reserve_checkout_stock(uuid, uuid, integer) TO hygienic_app;
GRANT EXECUTE ON FUNCTION app.record_checkout_order(uuid) TO hygienic_app;
GRANT EXECUTE ON FUNCTION app.create_checkout_payment(uuid, text, text, text, text) TO hygienic_app;
