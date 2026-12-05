-- Part 3 privileged event boundary regression.
-- Runs as hygienic_app with the local fixtures from tests/fixtures.
BEGIN;

DO $part3$
BEGIN
  IF NOT EXISTS (
       SELECT 1
         FROM pg_index i
         JOIN pg_class idx ON idx.oid = i.indexrelid
         JOIN pg_namespace ns ON ns.oid = idx.relnamespace
        WHERE ns.nspname = 'app'
          AND idx.relname = 'carts_agent_unique'
          AND i.indisunique
     ) THEN
    RAISE EXCEPTION 'agent cart uniqueness index is missing';
  END IF;

  IF EXISTS (
       SELECT 1 FROM information_schema.columns
        WHERE table_schema = 'app'
          AND ((table_name = 'bookings' AND column_name = 'cancel_reason')
            OR (table_name = 'consult_outcomes' AND column_name = 'referral_note'))
     ) OR NOT EXISTS (
       SELECT 1 FROM information_schema.columns
        WHERE table_schema = 'app'
          AND table_name = 'bookings'
          AND column_name = 'cancel_reason_cipher'
     ) OR NOT EXISTS (
       SELECT 1 FROM information_schema.columns
        WHERE table_schema = 'app'
          AND table_name = 'consult_outcomes'
          AND column_name = 'referral_note_cipher'
     ) THEN
    RAISE EXCEPTION 'consultation free-text fields are not encrypted at rest';
  END IF;

  IF has_table_privilege(current_user, 'app.audit_log', 'INSERT')
     OR has_table_privilege(current_user, 'app.outbox', 'INSERT')
     OR has_table_privilege(current_user, 'app.payments', 'INSERT')
     OR has_table_privilege(current_user, 'app.agent_daily_spend', 'INSERT') THEN
    RAISE EXCEPTION 'runtime role has direct INSERT on a protected ledger/event table';
  END IF;

  IF NOT has_function_privilege(current_user, 'app.record_vendor_created(uuid)', 'EXECUTE')
     OR NOT has_function_privilege(current_user, 'app.record_vendor_order_status(uuid,uuid,text,text)', 'EXECUTE')
     OR NOT has_function_privilege(current_user, 'app.record_specialist_application(uuid)', 'EXECUTE')
     OR NOT has_function_privilege(current_user, 'app.record_consult_booking(uuid,text,text,text)', 'EXECUTE')
     OR NOT has_function_privilege(current_user, 'app.record_consult_message_created(uuid,uuid)', 'EXECUTE')
     OR NOT has_function_privilege(current_user, 'app.record_admin_decision(text,text,uuid,text,text,text)', 'EXECUTE') THEN
    RAISE EXCEPTION 'runtime role is missing a required scoped event function';
  END IF;
END
$part3$;

-- A vendor owner can emit the event only for its own registered shop.
SELECT set_config('app.user_id','00000000-0000-0000-0000-00000000000a',true);
SELECT set_config('app.role','vendor',true);
SELECT set_config('app.vendor_id','40000000-0000-0000-0000-00000000000a',true);
SELECT app.record_vendor_created('40000000-0000-0000-0000-00000000000a');

DO $part3$
BEGIN
  BEGIN
    PERFORM app.record_vendor_created('40000000-0000-0000-0000-00000000000b');
    RAISE EXCEPTION 'vendor event was accepted for a shop owned by another user';
  EXCEPTION WHEN insufficient_privilege THEN
    NULL;
  END;
END
$part3$;

-- A specialist can emit application and message events only as the recorded participant.
SELECT set_config('app.user_id','00000000-0000-0000-0000-00000000000c',true);
SELECT set_config('app.role','specialist',true);
SELECT set_config('app.vendor_id','',true);
SELECT set_config('app.specialist_id','50000000-0000-0000-0000-00000000000a',true);
SELECT app.record_specialist_application('50000000-0000-0000-0000-00000000000a');
SELECT app.record_consult_message_created(
  '52000000-0000-0000-0000-00000000000a',
  '53000000-0000-0000-0000-00000000000a'
);

-- A normal shopper cannot invoke administrator audit/event functions.
SELECT set_config('app.user_id','00000000-0000-0000-0000-00000000000e',true);
SELECT set_config('app.role','shopper',true);
SELECT set_config('app.specialist_id','',true);
DO $part3$
BEGIN
  BEGIN
    PERFORM app.record_admin_decision(
      'vendor.moderated','vendor',
      '40000000-0000-0000-0000-00000000000a',
      'test reason','pending','approved'
    );
    RAISE EXCEPTION 'non-admin was able to write administrator audit event';
  EXCEPTION WHEN insufficient_privilege THEN
    NULL;
  END;

  BEGIN
    PERFORM app.enqueue_product_moderated(
      '60000000-0000-0000-0000-000000000001',
      '40000000-0000-0000-0000-00000000000a',
      'active'
    );
    RAISE EXCEPTION 'non-admin was able to enqueue product moderation event';
  EXCEPTION WHEN insufficient_privilege THEN
    NULL;
  END;
END
$part3$;

ROLLBACK;
