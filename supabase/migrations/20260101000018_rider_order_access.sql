CREATE OR REPLACE FUNCTION app.is_order_rider(p_order_id uuid) RETURNS boolean
LANGUAGE sql STABLE SECURITY DEFINER
SET search_path = pg_catalog, app, pg_temp AS $$
  SELECT EXISTS (
    SELECT 1 FROM app.deliveries d
    WHERE d.order_id = p_order_id
      AND d.rider_user_id = app.current_user_id()
  )
$$;

REVOKE ALL ON FUNCTION app.is_order_rider(uuid) FROM PUBLIC;
GRANT EXECUTE ON FUNCTION app.is_order_rider(uuid)
TO authenticated, hygienic_app, hygienic_worker;

DROP POLICY orders_read ON app.orders;
CREATE POLICY orders_read ON app.orders FOR SELECT
USING (user_id = app.current_user_id()
  OR vendor_id = app.current_vendor_id()
  OR agent_id = app.current_agent_id()
  OR app.is_admin() OR app.is_system()
  OR app.is_order_rider(orders.id));

DROP POLICY orders_update ON app.orders;
CREATE POLICY orders_update ON app.orders FOR UPDATE
USING (vendor_id = app.current_vendor_id()
  OR user_id = app.current_user_id()
  OR app.is_admin() OR app.is_system()
  OR app.is_order_rider(orders.id))
WITH CHECK (vendor_id = app.current_vendor_id()
  OR user_id = app.current_user_id()
  OR app.is_admin() OR app.is_system()
  OR app.is_order_rider(orders.id));
