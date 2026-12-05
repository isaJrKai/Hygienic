-- Enable RLS on every private or tenant-owned application table.
DO $$
DECLARE
  table_name text;
BEGIN
  FOREACH table_name IN ARRAY ARRAY[
    'profiles','vendors','vendor_members','payout_destination_changes',
    'products','product_variants','product_images','inventory_movements',
    'addresses','carts','cart_items','orders','order_items','payments',
    'payment_events','ledger_entries','deliveries','payouts','reviews',
    'notifications','specialists','specialist_categories','consult_services',
    'availability_rules','availability_exceptions','bookings',
    'consult_messages','consult_outcomes','consult_reviews',
    'sensitive_access_log','agents','quotes','agent_actions',
    'agent_daily_spend','idempotency_keys'
  ]
  LOOP
    EXECUTE format('ALTER TABLE app.%I ENABLE ROW LEVEL SECURITY', table_name);
    EXECUTE format('ALTER TABLE app.%I FORCE ROW LEVEL SECURITY', table_name);
  END LOOP;
END $$;

-- Profiles
CREATE POLICY profiles_read_self
ON app.profiles FOR SELECT
USING (id = app.current_user_id() OR app.is_admin() OR app.is_system());

CREATE POLICY profiles_update_self
ON app.profiles FOR UPDATE
USING (id = app.current_user_id() OR app.is_admin() OR app.is_system())
WITH CHECK (id = app.current_user_id() OR app.is_admin() OR app.is_system());

-- Vendors and membership
CREATE POLICY vendors_public_read
ON app.vendors FOR SELECT
USING (
  (status = 'approved' AND deleted_at IS NULL)
  OR owner_user_id = app.current_user_id()
  OR id = app.current_vendor_id()
  OR app.is_admin()
  OR app.is_system()
);

CREATE POLICY vendors_create
ON app.vendors FOR INSERT
WITH CHECK (
  owner_user_id = app.current_user_id()
  OR app.is_admin()
  OR app.is_system()
);

CREATE POLICY vendors_update_own
ON app.vendors FOR UPDATE
USING (
  id = app.current_vendor_id()
  OR app.is_admin()
  OR app.is_system()
)
WITH CHECK (
  id = app.current_vendor_id()
  OR app.is_admin()
  OR app.is_system()
);

CREATE POLICY vendor_members_scope
ON app.vendor_members FOR SELECT
USING (
  vendor_id = app.current_vendor_id()
  OR user_id = app.current_user_id()
  OR app.is_admin()
  OR app.is_system()
);

CREATE POLICY vendor_members_manage
ON app.vendor_members FOR ALL
USING (
  vendor_id = app.current_vendor_id()
  OR app.is_admin()
  OR app.is_system()
)
WITH CHECK (
  vendor_id = app.current_vendor_id()
  OR app.is_admin()
  OR app.is_system()
);

CREATE POLICY payout_destination_scope
ON app.payout_destination_changes FOR SELECT
USING (
  vendor_id = app.current_vendor_id()
  OR specialist_id = app.current_specialist_id()
  OR app.is_admin()
  OR app.is_system()
);

CREATE POLICY payout_destination_create
ON app.payout_destination_changes FOR INSERT
WITH CHECK (
  requested_by = app.current_user_id()
  AND (
    vendor_id = app.current_vendor_id()
    OR specialist_id = app.current_specialist_id()
    OR app.is_admin()
    OR app.is_system()
  )
);

CREATE POLICY payout_destination_admin_update
ON app.payout_destination_changes FOR UPDATE
USING (app.is_admin() OR app.is_system())
WITH CHECK (app.is_admin() OR app.is_system());

-- Catalogue
CREATE POLICY products_read
ON app.products FOR SELECT
USING (
  (status = 'active' AND deleted_at IS NULL)
  OR vendor_id = app.current_vendor_id()
  OR app.is_admin()
  OR app.is_system()
);

CREATE POLICY products_write
ON app.products FOR ALL
USING (
  vendor_id = app.current_vendor_id()
  OR app.is_admin()
  OR app.is_system()
)
WITH CHECK (
  vendor_id = app.current_vendor_id()
  OR app.is_admin()
  OR app.is_system()
);

CREATE POLICY variants_read
ON app.product_variants FOR SELECT
USING (
  (
    is_active
    AND EXISTS (
      SELECT 1
      FROM app.products p
      WHERE p.id = product_id
        AND p.status = 'active'
        AND p.deleted_at IS NULL
    )
  )
  OR vendor_id = app.current_vendor_id()
  OR app.is_admin()
  OR app.is_system()
);

CREATE POLICY variants_write
ON app.product_variants FOR ALL
USING (
  vendor_id = app.current_vendor_id()
  OR app.is_admin()
  OR app.is_system()
)
WITH CHECK (
  vendor_id = app.current_vendor_id()
  OR app.is_admin()
  OR app.is_system()
);

CREATE POLICY product_images_read
ON app.product_images FOR SELECT
USING (
  EXISTS (
    SELECT 1
    FROM app.products p
    WHERE p.id = product_id
      AND (
        (p.status = 'active' AND p.deleted_at IS NULL)
        OR p.vendor_id = app.current_vendor_id()
        OR app.is_admin()
        OR app.is_system()
      )
  )
);

CREATE POLICY product_images_write
ON app.product_images FOR ALL
USING (
  vendor_id = app.current_vendor_id()
  OR app.is_admin()
  OR app.is_system()
)
WITH CHECK (
  vendor_id = app.current_vendor_id()
  OR app.is_admin()
  OR app.is_system()
);

CREATE POLICY inventory_scope
ON app.inventory_movements FOR SELECT
USING (
  vendor_id = app.current_vendor_id()
  OR app.is_admin()
  OR app.is_system()
);

CREATE POLICY inventory_insert
ON app.inventory_movements FOR INSERT
WITH CHECK (
  vendor_id = app.current_vendor_id()
  OR app.is_admin()
  OR app.is_system()
);

-- Shopper-owned records
CREATE POLICY addresses_owner
ON app.addresses FOR ALL
USING (
  user_id = app.current_user_id()
  OR app.is_admin()
  OR app.is_system()
)
WITH CHECK (
  user_id = app.current_user_id()
  OR app.is_admin()
  OR app.is_system()
);

CREATE POLICY carts_owner
ON app.carts FOR ALL
USING (
  user_id = app.current_user_id()
  OR agent_id = app.current_agent_id()
  OR app.is_admin()
  OR app.is_system()
)
WITH CHECK (
  user_id = app.current_user_id()
  OR agent_id = app.current_agent_id()
  OR app.is_admin()
  OR app.is_system()
);

CREATE POLICY cart_items_owner
ON app.cart_items FOR ALL
USING (
  EXISTS (
    SELECT 1
    FROM app.carts c
    WHERE c.id = cart_id
      AND (
        c.user_id = app.current_user_id()
        OR c.agent_id = app.current_agent_id()
        OR app.is_admin()
        OR app.is_system()
      )
  )
)
WITH CHECK (
  EXISTS (
    SELECT 1
    FROM app.carts c
    WHERE c.id = cart_id
      AND (
        c.user_id = app.current_user_id()
        OR c.agent_id = app.current_agent_id()
        OR app.is_admin()
        OR app.is_system()
      )
  )
);

-- Orders and fulfilment
CREATE POLICY orders_read
ON app.orders FOR SELECT
USING (
  user_id = app.current_user_id()
  OR vendor_id = app.current_vendor_id()
  OR agent_id = app.current_agent_id()
  OR app.is_admin()
  OR app.is_system()
  OR EXISTS (
    SELECT 1
    FROM app.deliveries d
    WHERE d.order_id = id
      AND d.rider_user_id = app.current_user_id()
  )
);

CREATE POLICY orders_insert
ON app.orders FOR INSERT
WITH CHECK (
  user_id = app.current_user_id()
  OR (
    agent_id = app.current_agent_id()
    AND EXISTS (
      SELECT 1
      FROM app.agents a
      WHERE a.id = agent_id
        AND a.owner_user_id = user_id
        AND a.status = 'active'
        AND 'order:create' = ANY(a.scopes)
        AND a.expires_at > now()
    )
  )
  OR app.is_system()
);

-- Direct order updates are restricted. The API must use guarded transition logic.
CREATE POLICY orders_update
ON app.orders FOR UPDATE
USING (
  vendor_id = app.current_vendor_id()
  OR user_id = app.current_user_id()
  OR app.is_admin()
  OR app.is_system()
  OR EXISTS (
    SELECT 1 FROM app.deliveries d
    WHERE d.order_id = id
      AND d.rider_user_id = app.current_user_id()
  )
)
WITH CHECK (
  vendor_id = app.current_vendor_id()
  OR user_id = app.current_user_id()
  OR app.is_admin()
  OR app.is_system()
  OR EXISTS (
    SELECT 1 FROM app.deliveries d
    WHERE d.order_id = id
      AND d.rider_user_id = app.current_user_id()
  )
);

CREATE POLICY order_items_scope
ON app.order_items FOR SELECT
USING (
  EXISTS (
    SELECT 1 FROM app.orders o
    WHERE o.id = order_id
  )
);

CREATE POLICY order_items_system_insert
ON app.order_items FOR INSERT
WITH CHECK (
  app.is_system()
  OR EXISTS (
    SELECT 1
    FROM app.orders o
    WHERE o.id = order_id
      AND o.user_id = app.current_user_id()
  )
);

CREATE POLICY payments_scope
ON app.payments FOR SELECT
USING (
  app.is_admin()
  OR app.is_system()
  OR EXISTS (
    SELECT 1 FROM app.orders o
    WHERE o.id = order_id
      AND (
        o.user_id = app.current_user_id()
        OR o.vendor_id = app.current_vendor_id()
      )
  )
  OR EXISTS (
    SELECT 1 FROM app.bookings b
    WHERE b.id = booking_id
      AND (
        b.client_user_id = app.current_user_id()
        OR b.specialist_id = app.current_specialist_id()
      )
  )
);

CREATE POLICY payments_system_write
ON app.payments FOR ALL
USING (app.is_system() OR app.is_admin())
WITH CHECK (app.is_system() OR app.is_admin());

CREATE POLICY payment_events_system
ON app.payment_events FOR ALL
USING (app.is_system() OR app.is_admin())
WITH CHECK (app.is_system() OR app.is_admin());

CREATE POLICY ledger_read
ON app.ledger_entries FOR SELECT
USING (
  vendor_id = app.current_vendor_id()
  OR specialist_id = app.current_specialist_id()
  OR app.is_admin()
  OR app.is_system()
);

CREATE POLICY ledger_system_insert
ON app.ledger_entries FOR INSERT
WITH CHECK (
  app.is_system()
  OR app.current_role_name() IN ('finance_admin', 'super_admin')
);

CREATE POLICY deliveries_scope
ON app.deliveries FOR SELECT
USING (
  rider_user_id = app.current_user_id()
  OR vendor_id = app.current_vendor_id()
  OR app.is_admin()
  OR app.is_system()
  OR EXISTS (
    SELECT 1 FROM app.orders o
    WHERE o.id = order_id
      AND o.user_id = app.current_user_id()
  )
);

CREATE POLICY deliveries_update
ON app.deliveries FOR UPDATE
USING (
  rider_user_id = app.current_user_id()
  OR app.is_admin()
  OR app.is_system()
)
WITH CHECK (
  rider_user_id = app.current_user_id()
  OR app.is_admin()
  OR app.is_system()
);

CREATE POLICY deliveries_system_insert
ON app.deliveries FOR INSERT
WITH CHECK (app.is_admin() OR app.is_system());

CREATE POLICY payouts_read
ON app.payouts FOR SELECT
USING (
  vendor_id = app.current_vendor_id()
  OR specialist_id = app.current_specialist_id()
  OR app.is_admin()
  OR app.is_system()
);

CREATE POLICY payouts_finance_write
ON app.payouts FOR ALL
USING (
  app.current_role_name() IN ('finance_admin', 'super_admin')
  OR app.is_system()
)
WITH CHECK (
  app.current_role_name() IN ('finance_admin', 'super_admin')
  OR app.is_system()
);

CREATE POLICY reviews_public_read
ON app.reviews FOR SELECT
USING (
  status = 'published'
  OR user_id = app.current_user_id()
  OR vendor_id = app.current_vendor_id()
  OR app.is_admin()
);

CREATE POLICY reviews_buyer_insert
ON app.reviews FOR INSERT
WITH CHECK (user_id = app.current_user_id());

CREATE POLICY notifications_owner
ON app.notifications FOR SELECT
USING (
  user_id = app.current_user_id()
  OR app.is_admin()
  OR app.is_system()
);

CREATE POLICY notifications_system_write
ON app.notifications FOR ALL
USING (app.is_system())
WITH CHECK (app.is_system());

-- Specialists and consultations
CREATE POLICY specialists_read
ON app.specialists FOR SELECT
USING (
  (status = 'approved' AND deleted_at IS NULL)
  OR user_id = app.current_user_id()
  OR app.is_admin()
  OR app.is_system()
);

CREATE POLICY specialists_insert
ON app.specialists FOR INSERT
WITH CHECK (
  user_id = app.current_user_id()
  OR app.is_admin()
  OR app.is_system()
);

CREATE POLICY specialists_update
ON app.specialists FOR UPDATE
USING (
  user_id = app.current_user_id()
  OR app.is_admin()
  OR app.is_system()
)
WITH CHECK (
  user_id = app.current_user_id()
  OR app.is_admin()
  OR app.is_system()
);

CREATE POLICY specialist_categories_read
ON app.specialist_categories FOR SELECT
USING (
  EXISTS (
    SELECT 1 FROM app.specialists s
    WHERE s.id = specialist_id
      AND (
        s.status = 'approved'
        OR s.user_id = app.current_user_id()
        OR app.is_admin()
        OR app.is_system()
      )
  )
);

CREATE POLICY specialist_categories_admin_write
ON app.specialist_categories FOR ALL
USING (app.is_admin() OR app.is_system())
WITH CHECK (app.is_admin() OR app.is_system());

CREATE POLICY consult_services_read
ON app.consult_services FOR SELECT
USING (
  is_active
  OR specialist_id = app.current_specialist_id()
  OR app.is_admin()
  OR app.is_system()
);

CREATE POLICY consult_services_write
ON app.consult_services FOR ALL
USING (
  specialist_id = app.current_specialist_id()
  OR app.is_admin()
  OR app.is_system()
)
WITH CHECK (
  specialist_id = app.current_specialist_id()
  OR app.is_admin()
  OR app.is_system()
);

CREATE POLICY availability_owner
ON app.availability_rules FOR ALL
USING (
  specialist_id = app.current_specialist_id()
  OR app.is_admin()
  OR app.is_system()
)
WITH CHECK (
  specialist_id = app.current_specialist_id()
  OR app.is_admin()
  OR app.is_system()
);

CREATE POLICY availability_exceptions_owner
ON app.availability_exceptions FOR ALL
USING (
  specialist_id = app.current_specialist_id()
  OR app.is_admin()
  OR app.is_system()
)
WITH CHECK (
  specialist_id = app.current_specialist_id()
  OR app.is_admin()
  OR app.is_system()
);

CREATE POLICY bookings_participants
ON app.bookings FOR SELECT
USING (
  client_user_id = app.current_user_id()
  OR specialist_id = app.current_specialist_id()
  OR app.is_admin()
  OR app.is_system()
);

CREATE POLICY bookings_client_insert
ON app.bookings FOR INSERT
WITH CHECK (
  client_user_id = app.current_user_id()
  OR app.is_system()
);

CREATE POLICY bookings_participant_update
ON app.bookings FOR UPDATE
USING (
  client_user_id = app.current_user_id()
  OR specialist_id = app.current_specialist_id()
  OR app.is_admin()
  OR app.is_system()
)
WITH CHECK (
  client_user_id = app.current_user_id()
  OR specialist_id = app.current_specialist_id()
  OR app.is_admin()
  OR app.is_system()
);

CREATE POLICY messages_participants
ON app.consult_messages FOR SELECT
USING (
  EXISTS (
    SELECT 1 FROM app.bookings b
    WHERE b.id = booking_id
      AND (
        b.client_user_id = app.current_user_id()
        OR b.specialist_id = app.current_specialist_id()
        OR app.is_system()
      )
  )
);

CREATE POLICY messages_participant_insert
ON app.consult_messages FOR INSERT
WITH CHECK (
  sender_user_id = app.current_user_id()
  AND EXISTS (
    SELECT 1 FROM app.bookings b
    WHERE b.id = booking_id
      AND b.status IN ('confirmed', 'in_progress')
      AND (
        b.client_user_id = app.current_user_id()
        OR b.specialist_id = app.current_specialist_id()
      )
  )
  OR app.is_system()
);

CREATE POLICY outcomes_participants
ON app.consult_outcomes FOR SELECT
USING (
  EXISTS (
    SELECT 1 FROM app.bookings b
    WHERE b.id = booking_id
      AND (
        b.client_user_id = app.current_user_id()
        OR b.specialist_id = app.current_specialist_id()
        OR app.is_system()
      )
  )
);

CREATE POLICY outcomes_specialist_write
ON app.consult_outcomes FOR ALL
USING (
  EXISTS (
    SELECT 1 FROM app.bookings b
    WHERE b.id = booking_id
      AND (
        b.specialist_id = app.current_specialist_id()
        OR app.is_system()
      )
  )
)
WITH CHECK (
  EXISTS (
    SELECT 1 FROM app.bookings b
    WHERE b.id = booking_id
      AND (
        b.specialist_id = app.current_specialist_id()
        OR app.is_system()
      )
  )
);

CREATE POLICY consult_reviews_read
ON app.consult_reviews FOR SELECT
USING (
  status = 'published'
  OR client_user_id = app.current_user_id()
  OR specialist_id = app.current_specialist_id()
  OR app.is_admin()
);

CREATE POLICY consult_reviews_client_insert
ON app.consult_reviews FOR INSERT
WITH CHECK (
  client_user_id = app.current_user_id()
  AND EXISTS (
    SELECT 1 FROM app.bookings b
    WHERE b.id = booking_id
      AND b.client_user_id = app.current_user_id()
      AND b.specialist_id = specialist_id
      AND b.status = 'completed'
  )
);

-- No ordinary policy permits direct reading of sensitive_access_log.
CREATE POLICY sensitive_access_admin_insert
ON app.sensitive_access_log FOR INSERT
WITH CHECK (app.is_admin() OR app.is_system());

CREATE POLICY sensitive_access_superadmin_read
ON app.sensitive_access_log FOR SELECT
USING (
  app.current_role_name() = 'super_admin'
  OR app.is_system()
);

-- Agentic commerce
CREATE POLICY agents_owner
ON app.agents FOR SELECT
USING (
  owner_user_id = app.current_user_id()
  OR id = app.current_agent_id()
  OR app.is_admin()
  OR app.is_system()
);

CREATE POLICY agents_owner_write
ON app.agents FOR ALL
USING (
  owner_user_id = app.current_user_id()
  OR app.is_admin()
  OR app.is_system()
)
WITH CHECK (
  owner_user_id = app.current_user_id()
  OR app.is_admin()
  OR app.is_system()
);

CREATE POLICY quotes_scope
ON app.quotes FOR SELECT
USING (
  user_id = app.current_user_id()
  OR agent_id = app.current_agent_id()
  OR app.is_admin()
  OR app.is_system()
);

CREATE POLICY quotes_create
ON app.quotes FOR INSERT
WITH CHECK (
  user_id = app.current_user_id()
  OR (
    agent_id = app.current_agent_id()
    AND EXISTS (
      SELECT 1 FROM app.agents a
      WHERE a.id = agent_id
        AND a.owner_user_id = user_id
        AND a.status = 'active'
        AND a.expires_at > now()
        AND 'quote:read' = ANY(a.scopes)
    )
  )
  OR app.is_system()
);

CREATE POLICY quotes_confirm
ON app.quotes FOR UPDATE
USING (
  user_id = app.current_user_id()
  OR app.is_system()
)
WITH CHECK (
  user_id = app.current_user_id()
  OR app.is_system()
);

CREATE POLICY agent_actions_scope
ON app.agent_actions FOR SELECT
USING (
  owner_user_id = app.current_user_id()
  OR agent_id = app.current_agent_id()
  OR app.is_admin()
  OR app.is_system()
);

CREATE POLICY agent_actions_insert
ON app.agent_actions FOR INSERT
WITH CHECK (
  agent_id = app.current_agent_id()
  OR app.is_system()
);

CREATE POLICY agent_spend_scope
ON app.agent_daily_spend FOR SELECT
USING (
  agent_id = app.current_agent_id()
  OR EXISTS (
    SELECT 1 FROM app.agents a
    WHERE a.id = agent_id
      AND a.owner_user_id = app.current_user_id()
  )
  OR app.is_admin()
  OR app.is_system()
);

CREATE POLICY agent_spend_system_write
ON app.agent_daily_spend FOR ALL
USING (app.is_system())
WITH CHECK (app.is_system());

CREATE POLICY idempotency_scope
ON app.idempotency_keys FOR ALL
USING (
  scope = 'user:' || app.current_user_id()::text
  OR scope = 'agent:' || app.current_agent_id()::text
  OR app.is_system()
)
WITH CHECK (
  scope = 'user:' || app.current_user_id()::text
  OR scope = 'agent:' || app.current_agent_id()::text
  OR app.is_system()
);