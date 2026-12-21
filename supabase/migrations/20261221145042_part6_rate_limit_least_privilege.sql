-- Restrict the shared rate-limit table to the API operations it needs.
-- The bounded SECURITY DEFINER pruner remains the only deletion path.
DROP POLICY IF EXISTS api_rate_limit_windows_runtime_manage
  ON app.api_rate_limit_windows;

CREATE POLICY api_rate_limit_windows_runtime_read
  ON app.api_rate_limit_windows FOR SELECT TO hygienic_app
  USING (true);

CREATE POLICY api_rate_limit_windows_runtime_insert
  ON app.api_rate_limit_windows FOR INSERT TO hygienic_app
  WITH CHECK (true);

CREATE POLICY api_rate_limit_windows_runtime_update
  ON app.api_rate_limit_windows FOR UPDATE TO hygienic_app
  USING (true)
  WITH CHECK (true);

REVOKE ALL PRIVILEGES
  ON TABLE app.api_rate_limit_windows FROM hygienic_app;
GRANT SELECT, INSERT, UPDATE
  ON TABLE app.api_rate_limit_windows TO hygienic_app;
