CREATE TABLE app.orders (
  id              uuid PRIMARY KEY DEFAULT gen_random_uuid(),
  order_number    text NOT NULL UNIQUE CHECK (order_number ~ '^HYG-[A-HJ-NP-Z2-9]{6}$'),
  user_id         uuid NOT NULL REFERENCES app.profiles(id),
  vendor_id       uuid NOT NULL REFERENCES app.vendors(id),
  agent_id        uuid,                                           -- placed by an AI agent on the user's behalf
  status          text NOT NULL DEFAULT 'pending_payment'
                  CHECK (status IN ('pending_payment','paid','cod_confirmed','packing','out_for_delivery',
                                    'delivered','cancelled','refunded','failed')),
  payment_method  text NOT NULL CHECK (payment_method IN ('mtn_momo','airtel_money','cash_on_delivery')),
  subtotal_ugx    bigint NOT NULL CHECK (subtotal_ugx >= 0),
  delivery_fee_ugx bigint NOT NULL CHECK (delivery_fee_ugx >= 0),
  total_ugx       bigint NOT NULL CHECK (total_ugx = subtotal_ugx + delivery_fee_ugx),
  commission_ugx  bigint NOT NULL CHECK (commission_ugx >= 0 AND commission_ugx <= subtotal_ugx),
  vendor_net_ugx  bigint NOT NULL CHECK (vendor_net_ugx = subtotal_ugx - commission_ugx),
  address_snapshot jsonb NOT NULL,
  zone_id         uuid NOT NULL REFERENCES app.delivery_zones(id),
  customer_note   text CHECK (char_length(customer_note) <= 500),
  discreet_packaging boolean NOT NULL DEFAULT true,
  placed_at       timestamptz NOT NULL DEFAULT now(),
  paid_at         timestamptz,
  delivered_at    timestamptz,
  cancelled_at    timestamptz,
  cancel_reason   text CHECK (char_length(cancel_reason) <= 300),
  version         integer NOT NULL DEFAULT 1
);
CREATE INDEX orders_user_idx ON app.orders(user_id, placed_at DESC);
CREATE INDEX orders_vendor_status_idx ON app.orders(vendor_id, status, placed_at DESC);
CREATE INDEX orders_pending_idx ON app.orders(placed_at) WHERE status = 'pending_payment';

CREATE TABLE app.order_items (
  id              uuid PRIMARY KEY DEFAULT gen_random_uuid(),
  order_id        uuid NOT NULL REFERENCES app.orders(id) ON DELETE CASCADE,
  vendor_id       uuid NOT NULL REFERENCES app.vendors(id),
  variant_id      uuid NOT NULL REFERENCES app.product_variants(id),
  product_id      uuid NOT NULL REFERENCES app.products(id),
  product_name    text NOT NULL,
  variant_label   text NOT NULL,
  unit_price_ugx  bigint NOT NULL CHECK (unit_price_ugx >= 0),
  qty             integer NOT NULL CHECK (qty BETWEEN 1 AND 50),
  line_total_ugx  bigint NOT NULL CHECK (line_total_ugx = unit_price_ugx * qty)
);
CREATE INDEX order_items_order_idx ON app.order_items(order_id);

CREATE TABLE app.order_transitions (
  from_status   text NOT NULL,
  to_status     text NOT NULL,
  allowed_roles text[] NOT NULL,
  PRIMARY KEY (from_status, to_status)
);
INSERT INTO app.order_transitions VALUES
  ('pending_payment','paid',            '{system}'),
  ('pending_payment','cod_confirmed',   '{system,shopper}'),
  ('pending_payment','cancelled',       '{shopper,ops_admin,system}'),
  ('pending_payment','failed',          '{system}'),
  ('paid','packing',                    '{vendor}'),
  ('cod_confirmed','packing',           '{vendor}'),
  ('paid','cancelled',                  '{ops_admin,vendor}'),
  ('cod_confirmed','cancelled',         '{ops_admin,vendor,shopper}'),
  ('packing','out_for_delivery',        '{vendor,rider,ops_admin}'),
  ('out_for_delivery','delivered',      '{rider,ops_admin}'),
  ('out_for_delivery','cancelled',      '{ops_admin}'),
  ('delivered','refunded',              '{finance_admin}'),
  ('cancelled','refunded',              '{finance_admin}');

-- Bookings are created in migration 0009; payments reference either an order or a booking.
CREATE TABLE app.payments (
  id              uuid PRIMARY KEY DEFAULT gen_random_uuid(),
  order_id        uuid REFERENCES app.orders(id),
  booking_id      uuid,                                            -- FK added in 0009
  provider        text NOT NULL CHECK (provider IN ('mtn_momo','airtel_money','cash')),
  provider_ref    text,
  our_ref         text NOT NULL UNIQUE,
  payer_phone_e164 text NOT NULL CHECK (payer_phone_e164 ~ '^\+256[0-9]{9}$'),
  amount_ugx      bigint NOT NULL CHECK (amount_ugx > 0),
  currency        text NOT NULL DEFAULT 'UGX' CHECK (currency = 'UGX'),
  status          text NOT NULL DEFAULT 'initiated'
                  CHECK (status IN ('initiated','pending','succeeded','failed','expired','refunded')),
  initiated_at    timestamptz NOT NULL DEFAULT now(),
  completed_at    timestamptz,
  last_checked_at timestamptz,
  failure_code    text,
  raw_last_response jsonb,
  CHECK (num_nonnulls(order_id, booking_id) = 1)
);
CREATE INDEX payments_order_idx ON app.payments(order_id) WHERE order_id IS NOT NULL;
CREATE INDEX payments_booking_idx ON app.payments(booking_id) WHERE booking_id IS NOT NULL;
CREATE INDEX payments_pending_idx ON app.payments(last_checked_at NULLS FIRST) WHERE status IN ('initiated','pending');
CREATE UNIQUE INDEX payments_provider_ref_unique ON app.payments(provider, provider_ref) WHERE provider_ref IS NOT NULL;

CREATE TABLE app.payment_events (
  id              bigserial PRIMARY KEY,
  provider        text NOT NULL,
  event_key       text NOT NULL,
  received_at     timestamptz NOT NULL DEFAULT now(),
  processed_at    timestamptz,
  body            jsonb NOT NULL,
  signature_valid boolean NOT NULL,
  processing_error text,
  UNIQUE (provider, event_key)
);
CREATE INDEX payment_events_unprocessed_idx ON app.payment_events(received_at) WHERE processed_at IS NULL AND signature_valid;

CREATE TABLE app.ledger_entries (
  id              bigserial PRIMARY KEY,
  occurred_at     timestamptz NOT NULL DEFAULT now(),
  account         text NOT NULL CHECK (account IN (
                    'customer_receipts','consult_receipts','vendor_payable','specialist_payable',
                    'platform_commission','delivery_fees','rider_cash_holding','refunds','payouts')),
  vendor_id       uuid,
  specialist_id   uuid,
  order_id        uuid,
  booking_id      uuid,
  payment_id      uuid,
  payout_id       uuid,
  amount_ugx      bigint NOT NULL CHECK (amount_ugx <> 0),
  memo            text NOT NULL CHECK (char_length(memo) BETWEEN 1 AND 200)
);
CREATE INDEX ledger_vendor_idx ON app.ledger_entries(vendor_id, occurred_at DESC) WHERE vendor_id IS NOT NULL;
CREATE INDEX ledger_specialist_idx ON app.ledger_entries(specialist_id, occurred_at DESC) WHERE specialist_id IS NOT NULL;
CREATE INDEX ledger_order_idx ON app.ledger_entries(order_id) WHERE order_id IS NOT NULL;
CREATE INDEX ledger_booking_idx ON app.ledger_entries(booking_id) WHERE booking_id IS NOT NULL;
CREATE TRIGGER ledger_immutable BEFORE UPDATE OR DELETE ON app.ledger_entries FOR EACH ROW EXECUTE FUNCTION app.deny_mutation();