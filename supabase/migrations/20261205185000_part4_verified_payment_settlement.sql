-- Atomic, idempotent settlement after a verified provider status observation.
-- The provider observation is immutable evidence; this function alone changes payment/order
-- state and posts the matching ledger entries.

CREATE UNIQUE INDEX IF NOT EXISTS ledger_payment_account_unique
  ON app.ledger_entries(payment_id, account)
  WHERE payment_id IS NOT NULL;

CREATE OR REPLACE FUNCTION app.record_verified_payment_result(
  p_payment_id uuid,
  p_provider_ref text,
  p_status text,
  p_observation_id bigint
) RETURNS void
LANGUAGE plpgsql SECURITY DEFINER
SET search_path = pg_catalog, app, pg_temp AS $$
DECLARE
  v_payment app.payments%ROWTYPE;
  v_observation app.payment_provider_observations%ROWTYPE;
  v_order app.orders%ROWTYPE;
  v_booking app.bookings%ROWTYPE;
BEGIN
  IF p_status NOT IN ('succeeded','failed') OR p_provider_ref IS NULL THEN
    RAISE EXCEPTION 'final provider status and reference are required' USING ERRCODE = '22023';
  END IF;

  SELECT * INTO v_payment
    FROM app.payments WHERE id = p_payment_id FOR UPDATE;
  IF NOT FOUND THEN
    RAISE EXCEPTION 'payment does not exist' USING ERRCODE = 'P0002';
  END IF;

  IF v_payment.status IN ('succeeded','failed') THEN
    IF v_payment.status = p_status THEN RETURN; END IF;
    RAISE EXCEPTION 'payment already has a conflicting final status' USING ERRCODE = '23514';
  END IF;
  IF v_payment.status NOT IN ('initiated','pending') THEN
    RAISE EXCEPTION 'payment is not awaiting provider settlement' USING ERRCODE = '23514';
  END IF;

  IF v_payment.provider NOT IN ('mtn_momo','airtel_money') THEN
    RAISE EXCEPTION 'only mobile-money payments may be settled by provider evidence' USING ERRCODE = '42501';
  END IF;

  SELECT * INTO v_observation
    FROM app.payment_provider_observations
   WHERE id = p_observation_id
     AND payment_id = p_payment_id
     AND provider_ref = p_provider_ref
     AND observed_status = p_status;
  IF NOT FOUND
     OR NOT v_observation.amount_matches
     OR v_observation.amount_ugx <> v_payment.amount_ugx
     OR v_observation.expected_amount_ugx <> v_payment.amount_ugx
     OR v_observation.observed_currency <> 'UGX'
     OR v_observation.provider <> v_payment.provider THEN
    RAISE EXCEPTION 'provider observation does not prove the expected UGX amount' USING ERRCODE = '42501';
  END IF;

  IF v_payment.order_id IS NOT NULL THEN
    SELECT * INTO v_order FROM app.orders WHERE id = v_payment.order_id FOR UPDATE;
    IF NOT FOUND OR v_order.status <> 'pending_payment'
       OR v_order.total_ugx <> v_payment.amount_ugx THEN
      RAISE EXCEPTION 'order is not awaiting the exact verified payment amount' USING ERRCODE = '23514';
    END IF;
    UPDATE app.payments
       SET status = p_status, provider_ref = p_provider_ref,
           completed_at = now(), last_checked_at = now()
     WHERE id = p_payment_id;

    IF p_status = 'succeeded' THEN
      UPDATE app.orders SET status = 'paid' WHERE id = v_order.id;
      INSERT INTO app.ledger_entries
        (account, vendor_id, order_id, payment_id, amount_ugx, memo)
      VALUES
        ('customer_receipts', v_order.vendor_id, v_order.id, p_payment_id,
         -v_order.total_ugx, 'Verified mobile-money receipt'),
        ('vendor_payable', v_order.vendor_id, v_order.id, p_payment_id,
         v_order.vendor_net_ugx, 'Vendor payable from verified order');
      IF v_order.commission_ugx > 0 THEN
        INSERT INTO app.ledger_entries
          (account, vendor_id, order_id, payment_id, amount_ugx, memo)
        VALUES ('platform_commission', v_order.vendor_id, v_order.id, p_payment_id,
                v_order.commission_ugx, 'Platform commission from verified order');
      END IF;
      IF v_order.delivery_fee_ugx > 0 THEN
        INSERT INTO app.ledger_entries
          (account, vendor_id, order_id, payment_id, amount_ugx, memo)
        VALUES ('delivery_fees', v_order.vendor_id, v_order.id, p_payment_id,
                v_order.delivery_fee_ugx, 'Delivery fee from verified order');
      END IF;
      INSERT INTO app.outbox(topic, aggregate_id, payload)
      VALUES ('order.status_changed', v_order.id,
              jsonb_build_object('order_id', v_order.id, 'status', 'paid'));
    ELSE
      UPDATE app.orders SET status = 'failed' WHERE id = v_order.id;
      INSERT INTO app.outbox(topic, aggregate_id, payload)
      VALUES ('order.status_changed', v_order.id,
              jsonb_build_object('order_id', v_order.id, 'status', 'failed'));
    END IF;
  ELSE
    SELECT * INTO v_booking FROM app.bookings WHERE id = v_payment.booking_id FOR UPDATE;
    IF NOT FOUND OR v_booking.status <> 'pending_payment'
       OR v_booking.price_ugx <> v_payment.amount_ugx THEN
      RAISE EXCEPTION 'booking is not awaiting the exact verified payment amount' USING ERRCODE = '23514';
    END IF;
    UPDATE app.payments
       SET status = p_status, provider_ref = p_provider_ref,
           completed_at = now(), last_checked_at = now()
     WHERE id = p_payment_id;

    IF p_status = 'succeeded' THEN
      UPDATE app.bookings SET status = 'confirmed' WHERE id = v_booking.id;
      INSERT INTO app.ledger_entries
        (account, specialist_id, booking_id, payment_id, amount_ugx, memo)
      VALUES
        ('consult_receipts', v_booking.specialist_id, v_booking.id, p_payment_id,
         -v_booking.price_ugx, 'Verified consultation receipt'),
        ('specialist_payable', v_booking.specialist_id, v_booking.id, p_payment_id,
         v_booking.specialist_net_ugx, 'Specialist payable from verified consultation');
      IF v_booking.commission_ugx > 0 THEN
        INSERT INTO app.ledger_entries
          (account, specialist_id, booking_id, payment_id, amount_ugx, memo)
        VALUES ('platform_commission', NULL, v_booking.id, p_payment_id,
                v_booking.commission_ugx, 'Platform commission from verified consultation');
      END IF;
      INSERT INTO app.outbox(topic, aggregate_id, payload)
      VALUES ('booking.status_changed', v_booking.id,
              jsonb_build_object('booking_id', v_booking.id, 'status', 'confirmed'));
    ELSE
      UPDATE app.bookings SET status = 'failed' WHERE id = v_booking.id;
      INSERT INTO app.outbox(topic, aggregate_id, payload)
      VALUES ('booking.status_changed', v_booking.id,
              jsonb_build_object('booking_id', v_booking.id, 'status', 'failed'));
    END IF;
  END IF;
END $$;

REVOKE ALL ON FUNCTION app.record_verified_payment_result(uuid,text,text,bigint)
  FROM PUBLIC, anon, authenticated, service_role, hygienic_app;
GRANT EXECUTE ON FUNCTION app.record_verified_payment_result(uuid,text,text,bigint)
  TO hygienic_worker;
