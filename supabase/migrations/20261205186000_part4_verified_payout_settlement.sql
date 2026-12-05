-- Payout status evidence and atomic ledger settlement.
ALTER TABLE app.payouts ADD COLUMN last_checked_at timestamptz;

CREATE TABLE app.payout_provider_observations (
  id bigserial PRIMARY KEY,
  payout_id uuid NOT NULL REFERENCES app.payouts(id) ON DELETE RESTRICT,
  network text NOT NULL CHECK (network IN ('mtn','airtel')),
  provider_ref text NOT NULL,
  observed_status text NOT NULL CHECK (observed_status IN ('pending','succeeded','failed')),
  amount_ugx bigint NOT NULL CHECK (amount_ugx > 0),
  expected_amount_ugx bigint NOT NULL CHECK (expected_amount_ugx > 0),
  amount_matches boolean NOT NULL,
  observed_currency text NOT NULL CHECK (char_length(observed_currency) = 3),
  observed_at timestamptz NOT NULL DEFAULT now(),
  UNIQUE (payout_id, provider_ref, observed_status)
);

ALTER TABLE app.payout_provider_observations ENABLE ROW LEVEL SECURITY;
ALTER TABLE app.payout_provider_observations FORCE ROW LEVEL SECURITY;

CREATE POLICY payout_observations_system_read
  ON app.payout_provider_observations FOR SELECT
  USING (app.is_system() OR app.is_admin());

CREATE POLICY payout_observations_system_insert
  ON app.payout_provider_observations FOR INSERT
  WITH CHECK (app.is_system());

CREATE TRIGGER payout_provider_observations_immutable
  BEFORE UPDATE OR DELETE ON app.payout_provider_observations
  FOR EACH ROW EXECUTE FUNCTION app.deny_mutation();

GRANT SELECT, INSERT ON app.payout_provider_observations TO hygienic_worker;
GRANT USAGE, SELECT ON SEQUENCE app.payout_provider_observations_id_seq TO hygienic_worker;

CREATE UNIQUE INDEX IF NOT EXISTS ledger_payout_order_account_unique
  ON app.ledger_entries(payout_id, order_id, account)
  WHERE payout_id IS NOT NULL AND order_id IS NOT NULL;

CREATE UNIQUE INDEX IF NOT EXISTS ledger_payout_booking_account_unique
  ON app.ledger_entries(payout_id, booking_id, account)
  WHERE payout_id IS NOT NULL AND booking_id IS NOT NULL;

CREATE OR REPLACE FUNCTION app.specialist_unpaid_balance(
  p_specialist_id uuid, p_until timestamptz
) RETURNS bigint
LANGUAGE sql STABLE AS $$
  SELECT COALESCE(SUM(b.specialist_net_ugx), 0)::bigint
    FROM app.bookings b
   WHERE b.specialist_id = p_specialist_id
     AND b.status = 'completed'
     AND b.completed_at <= p_until
     AND NOT EXISTS (
       SELECT 1 FROM app.ledger_entries le
        WHERE le.booking_id = b.id AND le.account = 'payouts'
     )
$$;

GRANT EXECUTE ON FUNCTION app.specialist_unpaid_balance(uuid,timestamptz)
  TO hygienic_app, hygienic_worker, authenticated;

CREATE OR REPLACE FUNCTION app.record_verified_payout_result(
  p_payout_id uuid,
  p_provider_ref text,
  p_status text,
  p_observation_id bigint
) RETURNS void
LANGUAGE plpgsql SECURITY DEFINER
SET search_path = pg_catalog, app, pg_temp AS $$
DECLARE
  v_payout app.payouts%ROWTYPE;
  v_observation app.payout_provider_observations%ROWTYPE;
  v_until timestamptz;
  v_expected bigint;
  r record;
BEGIN
  IF p_status IS NULL OR p_status NOT IN ('succeeded','failed')
     OR p_provider_ref IS NULL THEN
    RAISE EXCEPTION 'final payout status and provider reference are required'
      USING ERRCODE = '22023';
  END IF;

  SELECT * INTO v_payout FROM app.payouts WHERE id = p_payout_id FOR UPDATE;
  IF NOT FOUND THEN
    RAISE EXCEPTION 'payout does not exist' USING ERRCODE = 'P0002';
  END IF;
  IF v_payout.status IN ('confirmed','failed') THEN
    IF (v_payout.status = 'confirmed' AND p_status = 'succeeded')
       OR (v_payout.status = 'failed' AND p_status = 'failed') THEN
      RETURN;
    END IF;
    RAISE EXCEPTION 'payout already has a conflicting final status' USING ERRCODE = '23514';
  END IF;
  IF v_payout.status <> 'sent' THEN
    RAISE EXCEPTION 'payout is not awaiting provider confirmation' USING ERRCODE = '23514';
  END IF;

  SELECT * INTO v_observation
    FROM app.payout_provider_observations
   WHERE id = p_observation_id
     AND payout_id = p_payout_id
     AND provider_ref = p_provider_ref
     AND observed_status = p_status;
  IF NOT FOUND
     OR NOT v_observation.amount_matches
     OR v_observation.amount_ugx <> v_payout.amount_ugx
     OR v_observation.expected_amount_ugx <> v_payout.amount_ugx
     OR v_observation.observed_currency <> 'UGX'
     OR v_observation.network <> v_payout.network THEN
    RAISE EXCEPTION 'payout observation does not prove the approved UGX amount'
      USING ERRCODE = '42501';
  END IF;

  IF p_status = 'failed' THEN
    UPDATE app.payouts
       SET status = 'failed', provider_ref = p_provider_ref,
           failure_code = 'provider_failed', last_checked_at = now()
     WHERE id = p_payout_id;
    INSERT INTO app.outbox(topic, aggregate_id, payload)
    VALUES ('payout.status_changed', p_payout_id,
            jsonb_build_object('payout_id', p_payout_id, 'status', 'failed'));
    RETURN;
  END IF;

  v_until := ((v_payout.period_end + 1)::timestamp AT TIME ZONE 'Africa/Kampala');
  IF v_payout.vendor_id IS NOT NULL THEN
    v_expected := app.vendor_unpaid_balance(v_payout.vendor_id, v_until);
    IF v_expected <> v_payout.amount_ugx THEN
      RAISE EXCEPTION 'payout amount does not equal outstanding delivered vendor earnings'
        USING ERRCODE = '23514';
    END IF;
    FOR r IN
      SELECT o.id, o.vendor_net_ugx
        FROM app.orders o
       WHERE o.vendor_id = v_payout.vendor_id
         AND o.status = 'delivered'
         AND o.delivered_at <= v_until
         AND NOT EXISTS (
           SELECT 1 FROM app.ledger_entries le
            WHERE le.order_id = o.id AND le.account = 'payouts'
         )
       ORDER BY o.delivered_at, o.id
       FOR UPDATE
    LOOP
      INSERT INTO app.ledger_entries
        (account, vendor_id, order_id, payout_id, amount_ugx, memo)
      VALUES
        ('vendor_payable', v_payout.vendor_id, r.id, p_payout_id,
         -r.vendor_net_ugx, 'Vendor payable settled by verified payout'),
        ('payouts', v_payout.vendor_id, r.id, p_payout_id,
         r.vendor_net_ugx, 'Verified vendor payout');
    END LOOP;
  ELSE
    v_expected := app.specialist_unpaid_balance(v_payout.specialist_id, v_until);
    IF v_expected <> v_payout.amount_ugx THEN
      RAISE EXCEPTION 'payout amount does not equal outstanding completed consultation earnings'
        USING ERRCODE = '23514';
    END IF;
    FOR r IN
      SELECT b.id, b.specialist_net_ugx
        FROM app.bookings b
       WHERE b.specialist_id = v_payout.specialist_id
         AND b.status = 'completed'
         AND b.completed_at <= v_until
         AND NOT EXISTS (
           SELECT 1 FROM app.ledger_entries le
            WHERE le.booking_id = b.id AND le.account = 'payouts'
         )
       ORDER BY b.completed_at, b.id
       FOR UPDATE
    LOOP
      INSERT INTO app.ledger_entries
        (account, specialist_id, booking_id, payout_id, amount_ugx, memo)
      VALUES
        ('specialist_payable', v_payout.specialist_id, r.id, p_payout_id,
         -r.specialist_net_ugx, 'Specialist payable settled by verified payout'),
        ('payouts', v_payout.specialist_id, r.id, p_payout_id,
         r.specialist_net_ugx, 'Verified specialist payout');
    END LOOP;
  END IF;

  UPDATE app.payouts
     SET status = 'confirmed', provider_ref = p_provider_ref,
         confirmed_at = now(), last_checked_at = now()
   WHERE id = p_payout_id;
  INSERT INTO app.outbox(topic, aggregate_id, payload)
  VALUES ('payout.status_changed', p_payout_id,
          jsonb_build_object('payout_id', p_payout_id, 'status', 'confirmed'));
END $$;

REVOKE ALL ON FUNCTION app.record_verified_payout_result(uuid,text,text,bigint)
  FROM PUBLIC, anon, authenticated, service_role, hygienic_app;
GRANT EXECUTE ON FUNCTION app.record_verified_payout_result(uuid,text,text,bigint)
  TO hygienic_worker;
