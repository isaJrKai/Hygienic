-- Part 6: close the remaining internal-schema RLS gaps, add shared API
-- rate-limit storage, and cover the advisor-confirmed unindexed foreign keys.
-- Only the dedicated Rust API and worker roles receive access. Supabase client
-- roles remain explicitly denied at the grant layer.

-- Internal operational tables: policies mirror the intentionally narrow grants.
ALTER TABLE app.audit_log ENABLE ROW LEVEL SECURITY;
ALTER TABLE app.audit_log FORCE ROW LEVEL SECURITY;
CREATE POLICY audit_log_worker_read
  ON app.audit_log FOR SELECT TO hygienic_worker
  USING (app.is_system());
CREATE POLICY audit_log_worker_insert
  ON app.audit_log FOR INSERT TO hygienic_worker
  WITH CHECK (app.is_system());

ALTER TABLE app.outbox ENABLE ROW LEVEL SECURITY;
ALTER TABLE app.outbox FORCE ROW LEVEL SECURITY;
CREATE POLICY outbox_worker_select
  ON app.outbox FOR SELECT TO hygienic_worker
  USING (app.is_system());
CREATE POLICY outbox_worker_insert
  ON app.outbox FOR INSERT TO hygienic_worker
  WITH CHECK (app.is_system());
CREATE POLICY outbox_worker_update
  ON app.outbox FOR UPDATE TO hygienic_worker
  USING (app.is_system())
  WITH CHECK (app.is_system());
CREATE POLICY outbox_worker_delete
  ON app.outbox FOR DELETE TO hygienic_worker
  USING (app.is_system());

ALTER TABLE app.outbox_dead_letters ENABLE ROW LEVEL SECURITY;
ALTER TABLE app.outbox_dead_letters FORCE ROW LEVEL SECURITY;
CREATE POLICY outbox_dead_letters_worker_select
  ON app.outbox_dead_letters FOR SELECT TO hygienic_worker
  USING (app.is_system());
CREATE POLICY outbox_dead_letters_worker_insert
  ON app.outbox_dead_letters FOR INSERT TO hygienic_worker
  WITH CHECK (app.is_system());
CREATE POLICY outbox_dead_letters_worker_update
  ON app.outbox_dead_letters FOR UPDATE TO hygienic_worker
  USING (app.is_system())
  WITH CHECK (app.is_system());

ALTER TABLE app.platform_settings ENABLE ROW LEVEL SECURITY;
ALTER TABLE app.platform_settings FORCE ROW LEVEL SECURITY;
CREATE POLICY platform_settings_worker_read
  ON app.platform_settings FOR SELECT TO hygienic_worker
  USING (app.is_system());

-- These reference tables are read-only to the dedicated service roles.
-- They are not exposed to anon/authenticated because those roles have no grants.
ALTER TABLE app.hygiene_domains ENABLE ROW LEVEL SECURITY;
ALTER TABLE app.hygiene_domains FORCE ROW LEVEL SECURITY;
CREATE POLICY hygiene_domains_runtime_read
  ON app.hygiene_domains FOR SELECT TO hygienic_app, hygienic_worker
  USING (true);

ALTER TABLE app.categories ENABLE ROW LEVEL SECURITY;
ALTER TABLE app.categories FORCE ROW LEVEL SECURITY;
CREATE POLICY categories_runtime_read
  ON app.categories FOR SELECT TO hygienic_app, hygienic_worker
  USING (true);

ALTER TABLE app.delivery_zones ENABLE ROW LEVEL SECURITY;
ALTER TABLE app.delivery_zones FORCE ROW LEVEL SECURITY;
CREATE POLICY delivery_zones_runtime_read
  ON app.delivery_zones FOR SELECT TO hygienic_app, hygienic_worker
  USING (true);

ALTER TABLE app.order_transitions ENABLE ROW LEVEL SECURITY;
ALTER TABLE app.order_transitions FORCE ROW LEVEL SECURITY;
CREATE POLICY order_transitions_runtime_read
  ON app.order_transitions FOR SELECT TO hygienic_app, hygienic_worker
  USING (true);

ALTER TABLE app.booking_transitions ENABLE ROW LEVEL SECURITY;
ALTER TABLE app.booking_transitions FORCE ROW LEVEL SECURITY;
CREATE POLICY booking_transitions_runtime_read
  ON app.booking_transitions FOR SELECT TO hygienic_app, hygienic_worker
  USING (true);

-- Do not permit client roles to access internal tables, even if default grants
-- are changed in a future migration.
REVOKE ALL PRIVILEGES ON TABLE
  app.audit_log, app.outbox, app.outbox_dead_letters, app.platform_settings,
  app.hygiene_domains, app.categories, app.delivery_zones,
  app.order_transitions, app.booking_transitions
FROM anon, authenticated;

-- Shared, database-backed rate-limit windows. Bucket keys are HMAC-SHA256
-- digests; raw user IDs and IP addresses are never stored.
CREATE TABLE app.api_rate_limit_windows (
  bucket            text NOT NULL CHECK (char_length(bucket) BETWEEN 1 AND 64),
  bucket_key        bytea NOT NULL CHECK (octet_length(bucket_key) = 32),
  window_started_at timestamptz NOT NULL,
  request_count     integer NOT NULL CHECK (request_count > 0),
  expires_at        timestamptz NOT NULL,
  created_at        timestamptz NOT NULL DEFAULT now(),
  PRIMARY KEY (bucket, bucket_key, window_started_at),
  CHECK (expires_at > window_started_at)
);
CREATE INDEX api_rate_limit_windows_expiry_idx
  ON app.api_rate_limit_windows(expires_at);

ALTER TABLE app.api_rate_limit_windows ENABLE ROW LEVEL SECURITY;
ALTER TABLE app.api_rate_limit_windows FORCE ROW LEVEL SECURITY;
CREATE POLICY api_rate_limit_windows_runtime_manage
  ON app.api_rate_limit_windows FOR ALL TO hygienic_app
  USING (true)
  WITH CHECK (true);

GRANT SELECT, INSERT, UPDATE, DELETE
  ON app.api_rate_limit_windows TO hygienic_app;
REVOKE ALL PRIVILEGES
  ON app.api_rate_limit_windows FROM anon, authenticated, hygienic_worker;

-- Cover all 32 foreign keys flagged by the live Supabase database advisor.
-- These indexes also support parent deletion checks and common child lookups.
CREATE INDEX IF NOT EXISTS addresses_zone_id_fk_idx
  ON app.addresses(zone_id);
CREATE INDEX IF NOT EXISTS bookings_category_id_fk_idx
  ON app.bookings(category_id);
CREATE INDEX IF NOT EXISTS bookings_guardian_user_id_fk_idx
  ON app.bookings(guardian_user_id);
CREATE INDEX IF NOT EXISTS bookings_service_id_fk_idx
  ON app.bookings(service_id);
CREATE INDEX IF NOT EXISTS cart_items_variant_id_fk_idx
  ON app.cart_items(variant_id);
CREATE INDEX IF NOT EXISTS categories_parent_id_fk_idx
  ON app.categories(parent_id);
CREATE INDEX IF NOT EXISTS consult_messages_sender_user_id_fk_idx
  ON app.consult_messages(sender_user_id);
CREATE INDEX IF NOT EXISTS consult_reviews_client_user_id_fk_idx
  ON app.consult_reviews(client_user_id);
CREATE INDEX IF NOT EXISTS consult_reviews_specialist_id_fk_idx
  ON app.consult_reviews(specialist_id);
CREATE INDEX IF NOT EXISTS inventory_movements_vendor_id_fk_idx
  ON app.inventory_movements(vendor_id);
CREATE INDEX IF NOT EXISTS order_items_product_id_fk_idx
  ON app.order_items(product_id);
CREATE INDEX IF NOT EXISTS order_items_variant_id_fk_idx
  ON app.order_items(variant_id);
CREATE INDEX IF NOT EXISTS order_items_vendor_id_fk_idx
  ON app.order_items(vendor_id);
CREATE INDEX IF NOT EXISTS orders_zone_id_fk_idx
  ON app.orders(zone_id);
CREATE INDEX IF NOT EXISTS payout_destination_changes_vendor_id_fk_idx
  ON app.payout_destination_changes(vendor_id);
CREATE INDEX IF NOT EXISTS payout_destination_changes_specialist_id_fk_idx
  ON app.payout_destination_changes(specialist_id);
CREATE INDEX IF NOT EXISTS product_images_vendor_id_fk_idx
  ON app.product_images(vendor_id);
CREATE INDEX IF NOT EXISTS quotes_address_id_fk_idx
  ON app.quotes(address_id);
CREATE INDEX IF NOT EXISTS quotes_agent_id_fk_idx
  ON app.quotes(agent_id);
CREATE INDEX IF NOT EXISTS quotes_cart_id_fk_idx
  ON app.quotes(cart_id);
CREATE INDEX IF NOT EXISTS reviews_user_id_fk_idx
  ON app.reviews(user_id);
CREATE INDEX IF NOT EXISTS reviews_vendor_id_fk_idx
  ON app.reviews(vendor_id);
CREATE INDEX IF NOT EXISTS service_appointment_reservations_provider_member_fk_idx
  ON app.service_appointment_reservations(provider_id, assigned_member_user_id);
CREATE INDEX IF NOT EXISTS service_appointment_reservations_provider_location_fk_idx
  ON app.service_appointment_reservations(provider_id, location_id);
CREATE INDEX IF NOT EXISTS service_appointment_reservations_provider_offering_fk_idx
  ON app.service_appointment_reservations(provider_id, offering_id);
CREATE INDEX IF NOT EXISTS service_appointment_reservations_rescheduled_to_fk_idx
  ON app.service_appointment_reservations(rescheduled_to_id);
CREATE INDEX IF NOT EXISTS service_offering_availability_exceptions_provider_member_fk_idx
  ON app.service_offering_availability_exceptions(provider_id, member_user_id);
CREATE INDEX IF NOT EXISTS service_offering_availability_exceptions_provider_offering_fk_idx
  ON app.service_offering_availability_exceptions(provider_id, offering_id);
CREATE INDEX IF NOT EXISTS service_offering_availability_rules_provider_member_fk_idx
  ON app.service_offering_availability_rules(provider_id, member_user_id);
CREATE INDEX IF NOT EXISTS service_offerings_created_by_user_id_fk_idx
  ON app.service_offerings(created_by_user_id);
CREATE INDEX IF NOT EXISTS service_provider_members_invited_by_fk_idx
  ON app.service_provider_members(invited_by);
CREATE INDEX IF NOT EXISTS specialist_categories_category_id_fk_idx
  ON app.specialist_categories(category_id);


-- Expiry cleanup is performed by the restricted worker through this bounded
-- SECURITY DEFINER function. The worker cannot read rate-limit identities.
CREATE OR REPLACE FUNCTION app.prune_api_rate_limit_windows(p_batch integer DEFAULT 1000)
RETURNS integer
LANGUAGE plpgsql
SECURITY DEFINER
SET search_path = pg_catalog, app
AS $$
DECLARE
  v_deleted integer := 0;
BEGIN
  DELETE FROM app.api_rate_limit_windows AS target
   USING (
     SELECT ctid
       FROM app.api_rate_limit_windows
      WHERE expires_at < now()
      ORDER BY expires_at
      LIMIT LEAST(GREATEST(COALESCE(p_batch, 1000), 1), 5000)
   ) AS expired
   WHERE target.ctid = expired.ctid;

  GET DIAGNOSTICS v_deleted = ROW_COUNT;
  RETURN v_deleted;
END;
$$;

REVOKE ALL ON FUNCTION app.prune_api_rate_limit_windows(integer)
  FROM PUBLIC, anon, authenticated, hygienic_app;
GRANT EXECUTE ON FUNCTION app.prune_api_rate_limit_windows(integer)
  TO hygienic_worker;

-- The policies below previously used FOR ALL alongside distinct SELECT
-- policies. Their predicates were sound, but FOR ALL caused unnecessary
-- permissive SELECT overlap. Keep read scope in the read policies and restrict
-- these predicates to the write commands they were designed to protect.
DROP POLICY IF EXISTS agent_spend_system_write ON app.agent_daily_spend;
CREATE POLICY agent_spend_system_insert ON app.agent_daily_spend
  FOR INSERT WITH CHECK (app.is_system());
CREATE POLICY agent_spend_system_update ON app.agent_daily_spend
  FOR UPDATE USING (app.is_system()) WITH CHECK (app.is_system());
CREATE POLICY agent_spend_system_delete ON app.agent_daily_spend
  FOR DELETE USING (app.is_system());

DROP POLICY IF EXISTS agents_owner_write ON app.agents;
CREATE POLICY agents_owner_insert ON app.agents
  FOR INSERT WITH CHECK (
    owner_user_id = app.current_user_id() OR app.is_admin() OR app.is_system()
  );
CREATE POLICY agents_owner_update ON app.agents
  FOR UPDATE USING (
    owner_user_id = app.current_user_id() OR app.is_admin() OR app.is_system()
  ) WITH CHECK (
    owner_user_id = app.current_user_id() OR app.is_admin() OR app.is_system()
  );
CREATE POLICY agents_owner_delete ON app.agents
  FOR DELETE USING (
    owner_user_id = app.current_user_id() OR app.is_admin() OR app.is_system()
  );

DROP POLICY IF EXISTS outcomes_specialist_write ON app.consult_outcomes;
CREATE POLICY outcomes_specialist_insert ON app.consult_outcomes
  FOR INSERT WITH CHECK (
    EXISTS (
      SELECT 1 FROM app.bookings b
      WHERE b.id = consult_outcomes.booking_id
        AND (b.specialist_id = app.current_specialist_id() OR app.is_system())
    )
  );
CREATE POLICY outcomes_specialist_update ON app.consult_outcomes
  FOR UPDATE USING (
    EXISTS (
      SELECT 1 FROM app.bookings b
      WHERE b.id = consult_outcomes.booking_id
        AND (b.specialist_id = app.current_specialist_id() OR app.is_system())
    )
  ) WITH CHECK (
    EXISTS (
      SELECT 1 FROM app.bookings b
      WHERE b.id = consult_outcomes.booking_id
        AND (b.specialist_id = app.current_specialist_id() OR app.is_system())
    )
  );
CREATE POLICY outcomes_specialist_delete ON app.consult_outcomes
  FOR DELETE USING (
    EXISTS (
      SELECT 1 FROM app.bookings b
      WHERE b.id = consult_outcomes.booking_id
        AND (b.specialist_id = app.current_specialist_id() OR app.is_system())
    )
  );

DROP POLICY IF EXISTS consult_services_write ON app.consult_services;
CREATE POLICY consult_services_insert ON app.consult_services
  FOR INSERT WITH CHECK (
    specialist_id = app.current_specialist_id() OR app.is_admin() OR app.is_system()
  );
CREATE POLICY consult_services_update ON app.consult_services
  FOR UPDATE USING (
    specialist_id = app.current_specialist_id() OR app.is_admin() OR app.is_system()
  ) WITH CHECK (
    specialist_id = app.current_specialist_id() OR app.is_admin() OR app.is_system()
  );
CREATE POLICY consult_services_delete ON app.consult_services
  FOR DELETE USING (
    specialist_id = app.current_specialist_id() OR app.is_admin() OR app.is_system()
  );

DROP POLICY IF EXISTS notifications_system_write ON app.notifications;
CREATE POLICY notifications_system_insert ON app.notifications
  FOR INSERT WITH CHECK (app.is_system());
CREATE POLICY notifications_system_update ON app.notifications
  FOR UPDATE USING (app.is_system()) WITH CHECK (app.is_system());
CREATE POLICY notifications_system_delete ON app.notifications
  FOR DELETE USING (app.is_system());

DROP POLICY IF EXISTS payments_system_write ON app.payments;
CREATE POLICY payments_system_insert ON app.payments
  FOR INSERT WITH CHECK (app.is_system() OR app.is_admin());
CREATE POLICY payments_system_update ON app.payments
  FOR UPDATE USING (app.is_system() OR app.is_admin())
  WITH CHECK (app.is_system() OR app.is_admin());
CREATE POLICY payments_system_delete ON app.payments
  FOR DELETE USING (app.is_system() OR app.is_admin());

-- Preserve the SELECT capability that the former FOR ALL policy granted
-- to finance administrators while keeping the read policy as the single
-- permissive SELECT policy on payouts.
ALTER POLICY payouts_read ON app.payouts
  USING (
    vendor_id = app.current_vendor_id()
    OR specialist_id = app.current_specialist_id()
    OR app.is_admin()
    OR app.is_system()
    OR app.current_role_name() = ANY (ARRAY['finance_admin'::text, 'super_admin'::text])
  );

DROP POLICY IF EXISTS payouts_finance_write ON app.payouts;
CREATE POLICY payouts_finance_insert ON app.payouts
  FOR INSERT WITH CHECK (
    app.current_role_name() = ANY (ARRAY['finance_admin'::text, 'super_admin'::text])
    OR app.is_system()
  );
CREATE POLICY payouts_finance_update ON app.payouts
  FOR UPDATE USING (
    app.current_role_name() = ANY (ARRAY['finance_admin'::text, 'super_admin'::text])
    OR app.is_system()
  ) WITH CHECK (
    app.current_role_name() = ANY (ARRAY['finance_admin'::text, 'super_admin'::text])
    OR app.is_system()
  );
CREATE POLICY payouts_finance_delete ON app.payouts
  FOR DELETE USING (
    app.current_role_name() = ANY (ARRAY['finance_admin'::text, 'super_admin'::text])
    OR app.is_system()
  );

DROP POLICY IF EXISTS product_images_write ON app.product_images;
CREATE POLICY product_images_insert ON app.product_images
  FOR INSERT WITH CHECK (
    vendor_id = app.current_vendor_id() OR app.is_admin() OR app.is_system()
  );
CREATE POLICY product_images_update ON app.product_images
  FOR UPDATE USING (
    vendor_id = app.current_vendor_id() OR app.is_admin() OR app.is_system()
  ) WITH CHECK (
    vendor_id = app.current_vendor_id() OR app.is_admin() OR app.is_system()
  );
CREATE POLICY product_images_delete ON app.product_images
  FOR DELETE USING (
    vendor_id = app.current_vendor_id() OR app.is_admin() OR app.is_system()
  );

DROP POLICY IF EXISTS variants_write ON app.product_variants;
CREATE POLICY variants_insert ON app.product_variants
  FOR INSERT WITH CHECK (
    vendor_id = app.current_vendor_id() OR app.is_admin() OR app.is_system()
  );
CREATE POLICY variants_update ON app.product_variants
  FOR UPDATE USING (
    vendor_id = app.current_vendor_id() OR app.is_admin() OR app.is_system()
  ) WITH CHECK (
    vendor_id = app.current_vendor_id() OR app.is_admin() OR app.is_system()
  );
CREATE POLICY variants_delete ON app.product_variants
  FOR DELETE USING (
    vendor_id = app.current_vendor_id() OR app.is_admin() OR app.is_system()
  );

DROP POLICY IF EXISTS products_write ON app.products;
CREATE POLICY products_insert ON app.products
  FOR INSERT WITH CHECK (
    vendor_id = app.current_vendor_id() OR app.is_admin() OR app.is_system()
  );
CREATE POLICY products_update ON app.products
  FOR UPDATE USING (
    vendor_id = app.current_vendor_id() OR app.is_admin() OR app.is_system()
  ) WITH CHECK (
    vendor_id = app.current_vendor_id() OR app.is_admin() OR app.is_system()
  );
CREATE POLICY products_delete ON app.products
  FOR DELETE USING (
    vendor_id = app.current_vendor_id() OR app.is_admin() OR app.is_system()
  );

DROP POLICY IF EXISTS service_offerings_manage ON app.service_offerings;
CREATE POLICY service_offerings_insert ON app.service_offerings
  FOR INSERT WITH CHECK (
    source_consult_service_id IS NULL
    AND app.can_manage_service_provider(provider_id)
  );
CREATE POLICY service_offerings_update ON app.service_offerings
  FOR UPDATE USING (
    source_consult_service_id IS NULL
    AND app.can_manage_service_provider(provider_id)
  ) WITH CHECK (
    source_consult_service_id IS NULL
    AND app.can_manage_service_provider(provider_id)
  );
CREATE POLICY service_offerings_delete ON app.service_offerings
  FOR DELETE USING (
    source_consult_service_id IS NULL
    AND app.can_manage_service_provider(provider_id)
  );

DROP POLICY IF EXISTS service_provider_locations_manage ON app.service_provider_locations;
CREATE POLICY service_provider_locations_insert ON app.service_provider_locations
  FOR INSERT WITH CHECK (app.can_manage_service_provider(provider_id));
CREATE POLICY service_provider_locations_update ON app.service_provider_locations
  FOR UPDATE USING (app.can_manage_service_provider(provider_id))
  WITH CHECK (app.can_manage_service_provider(provider_id));
CREATE POLICY service_provider_locations_delete ON app.service_provider_locations
  FOR DELETE USING (app.can_manage_service_provider(provider_id));

DROP POLICY IF EXISTS specialist_categories_admin_write ON app.specialist_categories;
CREATE POLICY specialist_categories_admin_insert ON app.specialist_categories
  FOR INSERT WITH CHECK (app.is_admin() OR app.is_system());
CREATE POLICY specialist_categories_admin_update ON app.specialist_categories
  FOR UPDATE USING (app.is_admin() OR app.is_system())
  WITH CHECK (app.is_admin() OR app.is_system());
CREATE POLICY specialist_categories_admin_delete ON app.specialist_categories
  FOR DELETE USING (app.is_admin() OR app.is_system());

DROP POLICY IF EXISTS vendor_members_manage ON app.vendor_members;
CREATE POLICY vendor_members_insert ON app.vendor_members
  FOR INSERT WITH CHECK (
    vendor_id = app.current_vendor_id() OR app.is_admin() OR app.is_system()
  );
CREATE POLICY vendor_members_update ON app.vendor_members
  FOR UPDATE USING (
    vendor_id = app.current_vendor_id() OR app.is_admin() OR app.is_system()
  ) WITH CHECK (
    vendor_id = app.current_vendor_id() OR app.is_admin() OR app.is_system()
  );
CREATE POLICY vendor_members_delete ON app.vendor_members
  FOR DELETE USING (
    vendor_id = app.current_vendor_id() OR app.is_admin() OR app.is_system()
  );

