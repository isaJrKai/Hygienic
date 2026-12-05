CREATE TABLE app.deliveries (
  id              uuid PRIMARY KEY DEFAULT gen_random_uuid(),
  order_id        uuid NOT NULL UNIQUE REFERENCES app.orders(id),
  vendor_id       uuid NOT NULL REFERENCES app.vendors(id),
  rider_user_id   uuid REFERENCES app.profiles(id),
  status          text NOT NULL DEFAULT 'unassigned'
                  CHECK (status IN ('unassigned','assigned','picked_up','delivered','failed','returned')),
  assigned_at     timestamptz,
  picked_up_at    timestamptz,
  delivered_at    timestamptz,
  cod_collected_ugx bigint CHECK (cod_collected_ugx IS NULL OR cod_collected_ugx >= 0),
  proof_otp_hash  bytea,
  failure_reason  text CHECK (char_length(failure_reason) <= 300)
);
CREATE INDEX deliveries_rider_idx ON app.deliveries(rider_user_id, status);
CREATE INDEX deliveries_vendor_idx ON app.deliveries(vendor_id, status);

CREATE TABLE app.payouts (
  id              uuid PRIMARY KEY DEFAULT gen_random_uuid(),
  vendor_id       uuid REFERENCES app.vendors(id),
  specialist_id   uuid,                              -- FK added in 0009
  period_start    date NOT NULL,
  period_end      date NOT NULL CHECK (period_end >= period_start),
  amount_ugx      bigint NOT NULL CHECK (amount_ugx > 0),
  destination_phone_e164 text NOT NULL CHECK (destination_phone_e164 ~ '^\+256[0-9]{9}$'),
  network         text NOT NULL CHECK (network IN ('mtn','airtel')),
  status          text NOT NULL DEFAULT 'pending_approval'
                  CHECK (status IN ('pending_approval','approved','sent','confirmed','failed','cancelled')),
  our_ref         text NOT NULL UNIQUE,
  provider_ref    text,
  requires_second_approval boolean NOT NULL DEFAULT false,
  approved_by     uuid,
  approved_at     timestamptz,
  second_approved_by uuid,
  second_approved_at timestamptz,
  sent_at         timestamptz,
  confirmed_at    timestamptz,
  failure_code    text,
  CHECK (num_nonnulls(vendor_id, specialist_id) = 1),
  CHECK (second_approved_by IS NULL OR second_approved_by <> approved_by)
);
CREATE UNIQUE INDEX payouts_vendor_period ON app.payouts(vendor_id, period_start, period_end) WHERE vendor_id IS NOT NULL;
CREATE UNIQUE INDEX payouts_specialist_period ON app.payouts(specialist_id, period_start, period_end) WHERE specialist_id IS NOT NULL;

CREATE TABLE app.platform_settings (
  key         text PRIMARY KEY,
  value       jsonb NOT NULL,
  updated_by  uuid,
  updated_at  timestamptz NOT NULL DEFAULT now()
);
INSERT INTO app.platform_settings (key, value) VALUES
  ('payout_dual_approval_threshold_ugx', '2000000'),
  ('cod_max_order_ugx', '300000'),
  ('pending_payment_expiry_minutes', '15'),
  ('guest_cart_retention_days', '30'),
  ('booking_horizon_days', '30'),
  ('booking_min_notice_minutes', '30'),
  ('agent_max_order_ugx_without_confirmation', '0');

CREATE TABLE app.reviews (
  id              uuid PRIMARY KEY DEFAULT gen_random_uuid(),
  order_id        uuid NOT NULL REFERENCES app.orders(id),
  product_id      uuid NOT NULL REFERENCES app.products(id),
  vendor_id       uuid NOT NULL REFERENCES app.vendors(id),
  user_id         uuid NOT NULL REFERENCES app.profiles(id),
  rating          smallint NOT NULL CHECK (rating BETWEEN 1 AND 5),
  body            text CHECK (char_length(body) <= 1000),
  status          text NOT NULL DEFAULT 'published' CHECK (status IN ('published','hidden')),
  created_at      timestamptz NOT NULL DEFAULT now(),
  UNIQUE (order_id, product_id)
);
CREATE INDEX reviews_product_idx ON app.reviews(product_id) WHERE status = 'published';

-- Only buyers of delivered orders may review the products in that order.
CREATE OR REPLACE FUNCTION app.enforce_review_eligibility() RETURNS trigger
LANGUAGE plpgsql AS $$
BEGIN
  IF NOT EXISTS (
    SELECT 1 FROM app.orders o JOIN app.order_items oi ON oi.order_id = o.id
     WHERE o.id = NEW.order_id AND o.user_id = NEW.user_id AND o.status = 'delivered'
       AND oi.product_id = NEW.product_id AND o.vendor_id = NEW.vendor_id
  ) THEN
    RAISE EXCEPTION 'reviews require a delivered order containing this product' USING ERRCODE = '42501';
  END IF;
  RETURN NEW;
END $$;
CREATE TRIGGER reviews_eligibility BEFORE INSERT ON app.reviews FOR EACH ROW EXECUTE FUNCTION app.enforce_review_eligibility();