-- The Rust application and worker access app data through dedicated Postgres
-- roles. Keep the application schema off the public Data API surface while the
-- remaining table-specific RLS policies are being finalised.
--
-- Do not revoke schema usage or helper-function execution: Supabase Storage
-- policies call app.current_user_id(), app.current_vendor_id() and app.is_admin().
REVOKE ALL PRIVILEGES ON TABLE
  app.audit_log,
  app.outbox,
  app.outbox_dead_letters,
  app.hygiene_domains,
  app.categories,
  app.delivery_zones,
  app.order_transitions,
  app.platform_settings,
  app.booking_transitions
FROM anon, authenticated;
