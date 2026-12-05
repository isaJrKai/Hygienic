BEGIN;

SELECT set_config('app.role','',true);

DO $$
BEGIN
  IF app.is_system() IS DISTINCT FROM false THEN
    RAISE EXCEPTION 'missing system context must not be treated as system';
  END IF;
END $$;

DO $$
DECLARE
  missing_rls text[];
BEGIN
  SELECT array_agg(c.relname ORDER BY c.relname)
  INTO missing_rls
  FROM pg_class c
  JOIN pg_namespace n ON n.oid = c.relnamespace
  WHERE n.nspname = 'app'
    AND c.relkind = 'r'
    AND c.relname NOT IN (
      'hygiene_domains','categories','delivery_zones','order_transitions',
      'booking_transitions','platform_settings','outbox','outbox_dead_letters',
      'audit_log'
    )
    AND NOT c.relrowsecurity;

  IF missing_rls IS NOT NULL THEN
    RAISE EXCEPTION 'tables missing RLS: %', missing_rls;
  END IF;
END $$;

DO $$
BEGIN
  IF EXISTS (
    SELECT 1 FROM pg_roles
    WHERE rolname IN ('hygienic_app','hygienic_worker')
      AND (rolsuper OR rolbypassrls OR rolcreaterole OR rolcreatedb)
  ) THEN
    RAISE EXCEPTION 'application database role has excessive privileges';
  END IF;
END $$;

DO $$
BEGIN
  IF has_table_privilege('hygienic_app', 'app.audit_log', 'UPDATE')
     OR has_table_privilege('hygienic_app', 'app.audit_log', 'DELETE')
     OR has_table_privilege('hygienic_app', 'app.ledger_entries', 'UPDATE')
     OR has_table_privilege('hygienic_worker', 'app.ledger_entries', 'DELETE') THEN
    RAISE EXCEPTION 'immutable table grants are unsafe';
  END IF;
END $$;

DO $$
BEGIN
  IF (SELECT count(*) FROM app.hygiene_domains) < 18 THEN
    RAISE EXCEPTION 'expected at least 18 hygiene domains';
  END IF;
  IF (SELECT count(*) FROM app.categories) < 25 THEN
    RAISE EXCEPTION 'expected at least 25 seeded categories';
  END IF;
END $$;

ROLLBACK;