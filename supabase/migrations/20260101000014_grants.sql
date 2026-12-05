-- Revoke broad defaults first.
REVOKE ALL ON SCHEMA app FROM PUBLIC;
REVOKE ALL ON ALL TABLES IN SCHEMA app FROM PUBLIC;
REVOKE ALL ON ALL SEQUENCES IN SCHEMA app FROM PUBLIC;
REVOKE ALL ON ALL FUNCTIONS IN SCHEMA app FROM PUBLIC;

GRANT USAGE ON SCHEMA app TO anon, authenticated, hygienic_app, hygienic_worker, service_role;

-- Public catalogue and reference data.
GRANT SELECT ON
  app.hygiene_domains,
  app.categories,
  app.delivery_zones,
  app.agent_catalogue,
  app.order_transitions,
  app.booking_transitions
TO anon, authenticated, hygienic_app, hygienic_worker;

GRANT SELECT ON
  app.vendors,
  app.products,
  app.product_variants,
  app.product_images,
  app.reviews,
  app.specialists,
  app.specialist_categories,
  app.consult_services,
  app.consult_reviews
TO anon, authenticated, hygienic_app, hygienic_worker;

-- Signed-in users. RLS remains authoritative.
GRANT SELECT, INSERT, UPDATE, DELETE ON
  app.profiles,
  app.vendors,
  app.vendor_members,
  app.payout_destination_changes,
  app.products,
  app.product_variants,
  app.product_images,
  app.addresses,
  app.carts,
  app.cart_items,
  app.orders,
  app.order_items,
  app.reviews,
  app.specialists,
  app.consult_services,
  app.availability_rules,
  app.availability_exceptions,
  app.bookings,
  app.consult_messages,
  app.consult_outcomes,
  app.consult_reviews,
  app.agents,
  app.quotes
TO authenticated, hygienic_app;

GRANT SELECT ON
  app.inventory_movements,
  app.payments,
  app.ledger_entries,
  app.deliveries,
  app.payouts,
  app.notifications,
  app.agent_actions,
  app.agent_daily_spend
TO authenticated, hygienic_app;

GRANT INSERT ON
  app.inventory_movements,
  app.notifications,
  app.agent_actions,
  app.idempotency_keys
TO hygienic_app;

GRANT SELECT, INSERT, UPDATE, DELETE ON app.idempotency_keys TO hygienic_app;

-- Worker capabilities.
GRANT SELECT ON ALL TABLES IN SCHEMA app TO hygienic_worker;
GRANT INSERT, UPDATE ON
  app.outbox,
  app.outbox_dead_letters,
  app.notifications,
  app.payments,
  app.payment_events,
  app.payouts,
  app.agent_daily_spend
TO hygienic_worker;
GRANT DELETE ON app.outbox TO hygienic_worker;
GRANT INSERT ON app.audit_log, app.ledger_entries, app.inventory_movements TO hygienic_worker;

-- Sequences.
GRANT USAGE, SELECT ON ALL SEQUENCES IN SCHEMA app
TO hygienic_app, hygienic_worker, authenticated, service_role;

-- Functions exposed intentionally.
GRANT EXECUTE ON FUNCTION app.available_slots(uuid, uuid, date, date)
TO anon, authenticated, hygienic_app;

GRANT EXECUTE ON FUNCTION app.anonymise_profile(uuid)
TO authenticated, hygienic_app;

GRANT EXECUTE ON FUNCTION app.admin_read_consult_messages(uuid, text)
TO authenticated, hygienic_app;

GRANT EXECUTE ON FUNCTION app.vendor_payable_balance(uuid),
  app.specialist_payable_balance(uuid)
TO authenticated, hygienic_app, hygienic_worker;

-- Keep internal helpers available to RLS expressions.
GRANT EXECUTE ON FUNCTION
  app.current_user_id(),
  app.current_role_name(),
  app.current_vendor_id(),
  app.current_specialist_id(),
  app.current_agent_id(),
  app.is_admin(),
  app.is_system()
TO anon, authenticated, hygienic_app, hygienic_worker;

-- Immutability and least privilege.
REVOKE UPDATE, DELETE ON
  app.audit_log,
  app.ledger_entries,
  app.inventory_movements,
  app.agent_actions,
  app.sensitive_access_log
FROM authenticated, hygienic_app, hygienic_worker;

-- Default privileges for later migrations. Do not grant application roles automatically;
-- every new table must receive an explicit grant and RLS policy.
ALTER DEFAULT PRIVILEGES IN SCHEMA app REVOKE ALL ON TABLES FROM PUBLIC;
ALTER DEFAULT PRIVILEGES IN SCHEMA app REVOKE ALL ON FUNCTIONS FROM PUBLIC;
ALTER DEFAULT PRIVILEGES IN SCHEMA app REVOKE ALL ON SEQUENCES FROM PUBLIC;