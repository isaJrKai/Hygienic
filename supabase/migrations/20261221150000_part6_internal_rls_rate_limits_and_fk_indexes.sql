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
