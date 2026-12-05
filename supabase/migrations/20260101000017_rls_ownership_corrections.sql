DROP POLICY order_items_scope ON app.order_items;
CREATE POLICY order_items_scope ON app.order_items FOR SELECT
USING (EXISTS (
 SELECT 1 FROM app.orders o
 WHERE o.id=order_items.order_id
 AND (o.user_id=app.current_user_id() OR o.vendor_id=app.current_vendor_id()
 OR o.agent_id=app.current_agent_id() OR app.is_admin() OR app.is_system())
));

DROP POLICY orders_read ON app.orders;
CREATE POLICY orders_read ON app.orders FOR SELECT
USING (user_id=app.current_user_id() OR vendor_id=app.current_vendor_id()
 OR agent_id=app.current_agent_id() OR app.is_admin() OR app.is_system()
 OR EXISTS (SELECT 1 FROM app.deliveries d WHERE d.order_id=orders.id AND d.rider_user_id=app.current_user_id()));

DROP POLICY orders_update ON app.orders;
CREATE POLICY orders_update ON app.orders FOR UPDATE
USING (vendor_id=app.current_vendor_id() OR user_id=app.current_user_id()
 OR app.is_admin() OR app.is_system()
 OR EXISTS (SELECT 1 FROM app.deliveries d WHERE d.order_id=orders.id AND d.rider_user_id=app.current_user_id()))
WITH CHECK (vendor_id=app.current_vendor_id() OR user_id=app.current_user_id()
 OR app.is_admin() OR app.is_system()
 OR EXISTS (SELECT 1 FROM app.deliveries d WHERE d.order_id=orders.id AND d.rider_user_id=app.current_user_id()));

DROP POLICY consult_reviews_client_insert ON app.consult_reviews;
CREATE POLICY consult_reviews_client_insert ON app.consult_reviews FOR INSERT
WITH CHECK (client_user_id=app.current_user_id() AND EXISTS (
 SELECT 1 FROM app.bookings b
 WHERE b.id=consult_reviews.booking_id
 AND b.client_user_id=app.current_user_id()
 AND b.specialist_id=consult_reviews.specialist_id
 AND b.status='completed'
));