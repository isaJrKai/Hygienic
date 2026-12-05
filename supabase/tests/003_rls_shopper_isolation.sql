BEGIN;

SELECT set_config('app.user_id','00000000-0000-0000-0000-00000000000a',true);
SELECT set_config('app.role','shopper',true);

DO $$
BEGIN
  IF EXISTS (
    SELECT 1 FROM app.addresses
    WHERE user_id = '00000000-0000-0000-0000-00000000000b'
  ) THEN
    RAISE EXCEPTION 'shopper A can read shopper B addresses';
  END IF;

  IF EXISTS (
    SELECT 1 FROM app.orders
    WHERE user_id = '00000000-0000-0000-0000-00000000000b'
  ) THEN
    RAISE EXCEPTION 'shopper A can read shopper B orders';
  END IF;

  IF EXISTS (
    SELECT 1 FROM app.notifications
    WHERE user_id = '00000000-0000-0000-0000-00000000000b'
  ) THEN
    RAISE EXCEPTION 'shopper A can read shopper B notifications';
  END IF;
END $$;


DO $$
BEGIN
  IF EXISTS (
    SELECT 1 FROM app.order_items oi
    JOIN app.orders o ON o.id = oi.order_id
    WHERE o.user_id = '00000000-0000-0000-0000-00000000000b'
  ) THEN
    RAISE EXCEPTION 'shopper A can read shopper B order items';
  END IF;\nEND $$;

ROLLBACK;