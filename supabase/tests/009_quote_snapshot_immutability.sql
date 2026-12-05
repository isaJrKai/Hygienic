-- A shopper may confirm and consume their own quote, but cannot rewrite its snapshot.
BEGIN;

SELECT set_config('app.user_id', '00000000-0000-0000-0000-00000000000a', true);
SELECT set_config('app.role', 'shopper', true);

DO $$
DECLARE
  v_quote_id uuid := gen_random_uuid();
  v_rows integer;
BEGIN
  INSERT INTO app.quotes (
    id, cart_id, user_id, agent_id, address_id, payment_method,
    lines, per_vendor, grand_total_ugx, requires_human_confirmation, expires_at
  ) VALUES (
    v_quote_id,
    '63000000-0000-0000-0000-000000000001',
    '00000000-0000-0000-0000-00000000000a',
    NULL,
    '62000000-0000-0000-0000-000000000001',
    'mtn_momo',
    '[{"variant_id":"61000000-0000-0000-0000-000000000001","vendor_id":"40000000-0000-0000-0000-00000000000a","qty":1,"unit_price_ugx":5000,"line_total_ugx":5000}]'::jsonb,
    '[{"vendor_id":"40000000-0000-0000-0000-00000000000a","subtotal_ugx":5000,"delivery_fee_ugx":5000,"total_ugx":10000}]'::jsonb,
    10000,
    true,
    now() + interval '10 minutes'
  );

  BEGIN
    UPDATE app.quotes SET grand_total_ugx = 1 WHERE id = v_quote_id;
    RAISE EXCEPTION 'shopper must not modify a frozen quote total';
  EXCEPTION WHEN insufficient_privilege THEN
    NULL;
  END;

  BEGIN
    UPDATE app.quotes SET lines = '[]'::jsonb WHERE id = v_quote_id;
    RAISE EXCEPTION 'shopper must not modify frozen quote lines';
  EXCEPTION WHEN insufficient_privilege THEN
    NULL;
  END;

  UPDATE app.quotes
     SET status = 'confirmed', confirmed_by_user_at = now()
   WHERE id = v_quote_id;
  GET DIAGNOSTICS v_rows = ROW_COUNT;
  IF v_rows <> 1 THEN
    RAISE EXCEPTION 'shopper must be able to confirm their own quote';
  END IF;

  BEGIN
    UPDATE app.quotes SET per_vendor = '[]'::jsonb WHERE id = v_quote_id;
    RAISE EXCEPTION 'shopper must not modify a confirmed quote snapshot';
  EXCEPTION WHEN insufficient_privilege THEN
    NULL;
  END;

  UPDATE app.quotes
     SET status = 'consumed',
         consumed_order_ids = ARRAY['64000000-0000-0000-0000-000000000001'::uuid]
   WHERE id = v_quote_id;
  GET DIAGNOSTICS v_rows = ROW_COUNT;
  IF v_rows <> 1 THEN
    RAISE EXCEPTION 'checkout must be able to consume the quote with an owned order';
  END IF;

  BEGIN
    UPDATE app.quotes SET grand_total_ugx = 2 WHERE id = v_quote_id;
    RAISE EXCEPTION 'shopper must not modify a consumed quote';
  EXCEPTION WHEN insufficient_privilege THEN
    NULL;
  END;
END
$$;

ROLLBACK;
