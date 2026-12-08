-- Pin search_path for the remaining helper and trigger functions.
-- Keep pg_temp last to prevent temporary objects shadowing app objects.
ALTER FUNCTION app.guard_order_transition()
  SET search_path = pg_catalog, app, pg_temp;
ALTER FUNCTION app.release_order_reservations()
  SET search_path = pg_catalog, app, pg_temp;
ALTER FUNCTION app.guard_booking_transition()
  SET search_path = pg_catalog, app, pg_temp;
ALTER FUNCTION app.vendor_unpaid_balance(uuid, timestamptz)
  SET search_path = pg_catalog, app, pg_temp;
ALTER FUNCTION app.protect_outbox_identity()
  SET search_path = pg_catalog, app, pg_temp;
ALTER FUNCTION app.specialist_unpaid_balance(uuid, timestamptz)
  SET search_path = pg_catalog, app, pg_temp;
