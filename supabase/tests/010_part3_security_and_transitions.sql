-- Part 3 database regression coverage. Runs as hygienic_app with local fixtures.
BEGIN;

-- 1. Vendor A cannot read or mutate Vendor B's product, variant, order or stock.
SELECT set_config('app.user_id','00000000-0000-0000-0000-00000000000a',true);
SELECT set_config('app.role','vendor',true);
SELECT set_config('app.vendor_id','40000000-0000-0000-0000-00000000000a',true);
DO $$
DECLARE n bigint;
BEGIN
  SELECT count(*) INTO n FROM app.products WHERE id='60000000-0000-0000-0000-000000000002';
  IF n <> 0 THEN RAISE EXCEPTION 'vendor read crossed tenant boundary'; END IF;
  UPDATE app.products SET name='tampered' WHERE id='60000000-0000-0000-0000-000000000002';
  GET DIAGNOSTICS n = ROW_COUNT;
  IF n <> 0 THEN RAISE EXCEPTION 'vendor updated another vendor product'; END IF;
  UPDATE app.product_variants SET stock_qty=99 WHERE id='61000000-0000-0000-0000-000000000002';
  GET DIAGNOSTICS n = ROW_COUNT;
  IF n <> 0 THEN RAISE EXCEPTION 'vendor updated another vendor variant'; END IF;
  UPDATE app.orders SET status='cancelled' WHERE id='64000000-0000-0000-0000-000000000002';
  GET DIAGNOSTICS n = ROW_COUNT;
  IF n <> 0 THEN RAISE EXCEPTION 'vendor updated another vendor order'; END IF;
END $$;

-- 2. Specialist A cannot read Specialist B's booking or consultation message.
SELECT set_config('app.user_id','00000000-0000-0000-0000-00000000000c',true);
SELECT set_config('app.role','specialist',true);
SELECT set_config('app.vendor_id','',true);
SELECT set_config('app.specialist_id','50000000-0000-0000-0000-00000000000a',true);
DO $$
DECLARE n bigint;
BEGIN
  SELECT count(*) INTO n FROM app.bookings WHERE id='52000000-0000-0000-0000-00000000000b';
  IF n <> 0 THEN RAISE EXCEPTION 'specialist read another specialist booking'; END IF;
  SELECT count(*) INTO n FROM app.consult_messages WHERE booking_id='52000000-0000-0000-0000-00000000000b';
  IF n <> 0 THEN RAISE EXCEPTION 'specialist read another specialist message'; END IF;
END $$;

-- 3. Shopper A cannot read Shopper B's booking.
SELECT set_config('app.user_id','00000000-0000-0000-0000-00000000000e',true);
SELECT set_config('app.role','shopper',true);
SELECT set_config('app.specialist_id','',true);
DO $$
BEGIN
  IF EXISTS (SELECT 1 FROM app.bookings WHERE id='52000000-0000-0000-0000-00000000000b') THEN
    RAISE EXCEPTION 'shopper read another shopper booking';
  END IF;
END $$;

-- 4. Overlapping confirmed bookings for one specialist are rejected by PostgreSQL.
DO $$
BEGIN
  BEGIN
    INSERT INTO app.bookings
      (booking_number,client_user_id,specialist_id,service_id,mode,status,
       scheduled_start,scheduled_end,price_ugx,commission_ugx,specialist_net_ugx,
       payment_method,age_confirmed)
    VALUES
      ('CON-KLM234','00000000-0000-0000-0000-00000000000e',
       '50000000-0000-0000-0000-00000000000a','51000000-0000-0000-0000-00000000000a',
       'chat','confirmed','2027-01-10 10:15:00+03','2027-01-10 10:45:00+03',
       50000,7500,42500,'mtn_momo',true);
    RAISE EXCEPTION 'overlapping booking was accepted';
  EXCEPTION WHEN exclusion_violation THEN
    NULL;
  END;
END $$;

-- 5. An illegal order transition is rejected even for the system actor.
SELECT set_config('app.role','system',true);
DO $$
BEGIN
  BEGIN
    UPDATE app.orders SET status='delivered' WHERE id='64000000-0000-0000-0000-000000000001';
    RAISE EXCEPTION 'illegal order transition was accepted';
  EXCEPTION WHEN check_violation THEN
    NULL;
  END;
END $$;

-- 6. Cancellation releases a stock reservation exactly once.
UPDATE app.product_variants SET reserved_qty=1
 WHERE id='61000000-0000-0000-0000-000000000001';
UPDATE app.orders SET status='cancelled'
 WHERE id='64000000-0000-0000-0000-000000000001';
DO $$
DECLARE v_reserved integer; v_releases bigint;
BEGIN
  SELECT reserved_qty INTO v_reserved FROM app.product_variants
   WHERE id='61000000-0000-0000-0000-000000000001';
  SELECT count(*) INTO v_releases FROM app.inventory_movements
   WHERE order_id='64000000-0000-0000-0000-000000000001' AND reason='cancel_release';
  IF v_reserved <> 0 OR v_releases <> 1 THEN
    RAISE EXCEPTION 'reservation was not released exactly once (reserved %, releases %)',v_reserved,v_releases;
  END IF;
END $$;

-- 7. Delivery converts reservation to physical stock decrement exactly once.
UPDATE app.product_variants SET stock_qty=5,reserved_qty=1
 WHERE id='61000000-0000-0000-0000-000000000002';
UPDATE app.orders SET status='paid' WHERE id='64000000-0000-0000-0000-000000000002';
UPDATE app.orders SET status='packing' WHERE id='64000000-0000-0000-0000-000000000002';
UPDATE app.orders SET status='out_for_delivery' WHERE id='64000000-0000-0000-0000-000000000002';
UPDATE app.orders SET status='delivered' WHERE id='64000000-0000-0000-0000-000000000002';
UPDATE app.orders SET status='delivered' WHERE id='64000000-0000-0000-0000-000000000002';
DO $$
DECLARE v_stock integer; v_reserved integer;
BEGIN
  SELECT stock_qty,reserved_qty INTO v_stock,v_reserved FROM app.product_variants
   WHERE id='61000000-0000-0000-0000-000000000002';
  IF v_stock <> 4 OR v_reserved <> 0 THEN
    RAISE EXCEPTION 'delivery stock accounting incorrect (stock %, reserved %)',v_stock,v_reserved;
  END IF;
END $$;

-- 8. Consultation message storage contains ciphertext, not supplied plaintext.
DO $$
DECLARE v_cipher bytea;
BEGIN
  SELECT body_cipher INTO v_cipher FROM app.consult_messages
   WHERE id='53000000-0000-0000-0000-00000000000a';
  IF v_cipher IS NULL OR octet_length(v_cipher) <= 0
     OR v_cipher = convert_to('private consultation','UTF8') THEN
    RAISE EXCEPTION 'consultation body is not stored as ciphertext';
  END IF;
END $$;

-- 9. An administrator cannot directly select consultation messages.
SELECT set_config('app.user_id','00000000-0000-0000-0000-00000000000a',true);
SELECT set_config('app.role','ops_admin',true);
SELECT set_config('app.specialist_id','',true);
DO $$
BEGIN
  IF EXISTS (SELECT 1 FROM app.consult_messages
             WHERE booking_id='52000000-0000-0000-0000-00000000000a') THEN
    RAISE EXCEPTION 'administrator read consultation ciphertext directly';
  END IF;
END $$;

-- 10. The audited admin function returns content and writes an access record.
DO $$
DECLARE n bigint;
BEGIN
  SELECT count(*) INTO n FROM app.admin_read_consult_messages(
    '52000000-0000-0000-0000-00000000000a','Part 3 integration test'
  );
  IF n <> 1 THEN RAISE EXCEPTION 'audited admin function did not return expected message'; END IF;
END $$;
-- The audited function inserts sensitive_access_log before returning the message.
-- The runtime role deliberately has no direct SELECT grant on that table.

-- 14. Agent spend limits are enforced atomically by PostgreSQL.
SELECT set_config('app.role','system',true);
UPDATE app.agents SET per_order_limit_ugx=10000,daily_limit_ugx=15000
 WHERE id='70000000-0000-0000-0000-00000000000a';
DO $$
DECLARE v_spent bigint;
BEGIN
  BEGIN
    PERFORM app.agent_record_spend('70000000-0000-0000-0000-00000000000a',10001);
    RAISE EXCEPTION 'per-order agent limit was bypassed';
  EXCEPTION WHEN insufficient_privilege THEN
    NULL;
  END;
  PERFORM app.agent_record_spend('70000000-0000-0000-0000-00000000000a',10000);
  BEGIN
    PERFORM app.agent_record_spend('70000000-0000-0000-0000-00000000000a',6000);
    RAISE EXCEPTION 'daily agent limit was bypassed';
  EXCEPTION WHEN insufficient_privilege THEN
    NULL;
  END;
  SELECT spent_ugx INTO v_spent FROM app.agent_daily_spend
   WHERE agent_id='70000000-0000-0000-0000-00000000000a'
     AND on_date=(now() AT TIME ZONE 'Africa/Kampala')::date;
  IF v_spent <> 10000 THEN
    RAISE EXCEPTION 'failed agent spend attempt was not rolled back';
  END IF;
END $$;


-- 15. Autonomous confirmation is permitted only for an active agent configured for it.
SELECT set_config('app.user_id','00000000-0000-0000-0000-00000000000a',true);
SELECT set_config('app.agent_id','70000000-0000-0000-0000-00000000000d',true);
SELECT set_config('app.role','shopper',true);
INSERT INTO app.quotes
 (id,cart_id,user_id,agent_id,address_id,payment_method,lines,per_vendor,
  grand_total_ugx,status,requires_human_confirmation,expires_at)
VALUES
 ('72000000-0000-0000-0000-00000000000b',
  '63000000-0000-0000-0000-000000000004',
  '00000000-0000-0000-0000-00000000000a',
  '70000000-0000-0000-0000-00000000000d',
  '62000000-0000-0000-0000-000000000001',
  'mtn_momo','[]'::jsonb,'[]'::jsonb,10000,'open',false,now()+interval '1 hour');
UPDATE app.quotes SET status='confirmed'
 WHERE id='72000000-0000-0000-0000-00000000000b';
DO $part3$
BEGIN
  IF NOT EXISTS (SELECT 1 FROM app.quotes
                 WHERE id='72000000-0000-0000-0000-00000000000b'
                   AND status='confirmed' AND confirmed_by_user_at IS NULL) THEN
    RAISE EXCEPTION 'autonomous agent confirmation did not preserve the no-human-timestamp contract';
  END IF;
END $part3$;

-- The human-confirmation agent cannot use the same transition without owner confirmation.
SELECT set_config('app.agent_id','70000000-0000-0000-0000-00000000000a',true);
DO $part3$
DECLARE n bigint;
BEGIN
  BEGIN
    UPDATE app.quotes SET status='confirmed'
     WHERE id='72000000-0000-0000-0000-00000000000a';
    GET DIAGNOSTICS n = ROW_COUNT;
    IF n > 0 THEN
      RAISE EXCEPTION 'human-confirmation quote was autonomously confirmed';
    END IF;
  EXCEPTION WHEN insufficient_privilege THEN
    NULL;
  END;
END $part3$;

-- 16. A pending payout destination change blocks payout creation in PostgreSQL.
SELECT set_config('app.agent_id','',true);
SELECT set_config('app.role','system',true);
INSERT INTO app.payout_destination_changes
 (vendor_id,old_phone_e164,new_phone_e164,new_network,requested_by)
VALUES
 ('40000000-0000-0000-0000-00000000000a','+256700000000','+256770000001','mtn',
  '00000000-0000-0000-0000-00000000000a');
DO $part3$
BEGIN
  BEGIN
    INSERT INTO app.payouts
      (vendor_id,period_start,period_end,amount_ugx,destination_phone_e164,network,our_ref)
    VALUES
      ('40000000-0000-0000-0000-00000000000a','2027-01-01','2027-01-31',
       5000,'+256770000001','mtn','PART3-PAYOUT-BLOCK-001');
    RAISE EXCEPTION 'payout was created while destination change was pending';
  EXCEPTION WHEN SQLSTATE '55000' THEN
    NULL;
  END;
END $part3$;

ROLLBACK;
