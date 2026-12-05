BEGIN;

DO $$
BEGIN
  BEGIN
    INSERT INTO app.product_variants
      (product_id, vendor_id, sku, label, price_ugx, stock_qty, reserved_qty)
    VALUES
      ('60000000-0000-0000-0000-000000000001',
       '40000000-0000-0000-0000-000000000001',
       'BAD-1','Bad',1000,1,2);
    RAISE EXCEPTION 'reserved quantity invariant was not enforced';
  EXCEPTION WHEN check_violation OR foreign_key_violation THEN
    NULL;
  END;
END $$;

DO $$
BEGIN
  IF EXISTS (
    SELECT 1 FROM app.order_transitions
    WHERE from_status = 'delivered' AND to_status = 'packing'
  ) THEN
    RAISE EXCEPTION 'illegal order transition exists';
  END IF;

  IF EXISTS (
    SELECT 1 FROM app.booking_transitions
    WHERE from_status = 'completed' AND to_status = 'in_progress'
  ) THEN
    RAISE EXCEPTION 'illegal booking transition exists';
  END IF;
END $$;

DO $$
BEGIN
  BEGIN
    INSERT INTO app.payments
      (provider, our_ref, payer_phone_e164, amount_ugx)
    VALUES ('mtn_momo','invalid-parent','+256700000001',1000);
    RAISE EXCEPTION 'payment without exactly one parent was accepted';
  EXCEPTION WHEN check_violation THEN
    NULL;
  END;
END $$;

ROLLBACK;