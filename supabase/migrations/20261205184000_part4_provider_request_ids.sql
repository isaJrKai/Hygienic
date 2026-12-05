-- Stable provider request UUIDs are separate from Hygienic business references.
-- MTN's X-Reference-Id is UUIDv4; provider_ref remains the provider transaction reference.

ALTER TABLE app.payments
  ADD COLUMN provider_request_id uuid;

UPDATE app.payments
   SET provider_request_id = gen_random_uuid()
 WHERE provider_request_id IS NULL
   AND status IN ('initiated','pending')
   AND provider IN ('mtn_momo','airtel_money');

CREATE UNIQUE INDEX payments_provider_request_id_idx
  ON app.payments(provider, provider_request_id)
  WHERE provider_request_id IS NOT NULL;

ALTER TABLE app.payouts
  ADD COLUMN provider_request_id uuid;

UPDATE app.payouts
   SET provider_request_id = gen_random_uuid()
 WHERE provider_request_id IS NULL
   AND status IN ('approved','sent');

CREATE UNIQUE INDEX payouts_provider_request_id_idx
  ON app.payouts(provider_request_id)
  WHERE provider_request_id IS NOT NULL;
