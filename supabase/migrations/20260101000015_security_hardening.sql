CREATE SCHEMA IF NOT EXISTS extensions;
ALTER EXTENSION citext SET SCHEMA extensions;
ALTER EXTENSION pg_trgm SET SCHEMA extensions;
ALTER EXTENSION btree_gist SET SCHEMA extensions;

DO $$
DECLARE f record;
BEGIN
  FOR f IN
    SELECT p.oid::regprocedure AS signature
    FROM pg_proc p JOIN pg_namespace n ON n.oid=p.pronamespace
    WHERE n.nspname='app'
  LOOP
    EXECUTE format('ALTER FUNCTION %s SET search_path = pg_catalog, app, pg_temp',f.signature);
  END LOOP;
END
$$;

REVOKE CREATE ON SCHEMA app FROM PUBLIC, anon, authenticated, hygienic_app, hygienic_worker, service_role;