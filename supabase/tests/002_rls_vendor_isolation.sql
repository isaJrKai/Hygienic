BEGIN;

-- Test fixture identities are represented by context variables. Fixture rows must be created
-- by tests/fixtures before this test in the final implementation.
SELECT set_config('app.user_id','00000000-0000-0000-0000-00000000000a',true);
SELECT set_config('app.vendor_id','40000000-0000-0000-0000-00000000000a',true);
SELECT set_config('app.role','vendor',true);

DO $$
DECLARE
  leaked integer;
BEGIN
  SELECT count(*) INTO leaked
  FROM app.products
  WHERE vendor_id = '40000000-0000-0000-0000-00000000000b'
    AND status = 'draft';

  IF leaked <> 0 THEN
    RAISE EXCEPTION 'vendor A can read vendor B draft products';
  END IF;
END $$;

DO $$
DECLARE
  changed integer;
BEGIN
  UPDATE app.product_variants
     SET price_ugx = 100
   WHERE vendor_id = '40000000-0000-0000-0000-00000000000b';

  GET DIAGNOSTICS changed = ROW_COUNT;
  IF changed <> 0 THEN
    RAISE EXCEPTION 'vendor A changed vendor B variants';
  END IF;
END $$;

DO $$
BEGIN
  IF EXISTS (
    SELECT 1 FROM app.orders
    WHERE vendor_id = '40000000-0000-0000-0000-00000000000b'
  ) THEN
    RAISE EXCEPTION 'vendor A can read vendor B orders';
  END IF;
END $$;


DO $$
BEGIN
  IF EXISTS (
    SELECT 1
    FROM app.order_items oi
    JOIN app.orders o ON o.id = oi.order_id
    WHERE o.vendor_id = '40000000-0000-0000-0000-00000000000b'
  ) THEN
    RAISE EXCEPTION 'vendor A can read vendor B order items';
  END IF;\nEND $$;

ROLLBACK;