-- Part 4 scheduling and provider observations.
-- Observations are not settlements: only a separate verified finance workflow may
-- transition an order to paid and post the corresponding immutable ledger entries.

ALTER TABLE app.outbox
  ADD COLUMN IF NOT EXISTS dedupe_key text;

CREATE UNIQUE INDEX IF NOT EXISTS outbox_dedupe_key_idx
  ON app.outbox(dedupe_key)
  WHERE dedupe_key IS NOT NULL;

CREATE TABLE IF NOT EXISTS app.payment_provider_observations (
  id bigserial PRIMARY KEY,
  payment_id uuid NOT NULL REFERENCES app.payments(id) ON DELETE RESTRICT,
  provider text NOT NULL CHECK (provider IN ('mtn_momo','airtel_money')),
  provider_ref text NOT NULL,
  observed_status text NOT NULL CHECK (observed_status IN ('pending','succeeded','failed')),
  amount_ugx bigint NOT NULL CHECK (amount_ugx > 0),
  currency text NOT NULL DEFAULT 'UGX' CHECK (currency = 'UGX'),
  observed_at timestamptz NOT NULL DEFAULT now(),
  UNIQUE (payment_id, provider_ref, observed_status)
);

ALTER TABLE app.payment_provider_observations ENABLE ROW LEVEL SECURITY;
ALTER TABLE app.payment_provider_observations FORCE ROW LEVEL SECURITY;

CREATE POLICY payment_observations_system_read
  ON app.payment_provider_observations FOR SELECT
  USING (app.is_system() OR app.is_admin());

CREATE POLICY payment_observations_system_insert
  ON app.payment_provider_observations FOR INSERT
  WITH CHECK (app.is_system());

GRANT SELECT, INSERT ON app.payment_provider_observations TO hygienic_worker, hygienic_app;
GRANT USAGE, SELECT ON SEQUENCE app.payment_provider_observations_id_seq TO hygienic_worker;

-- Observations are immutable evidence; no runtime role may rewrite provider results.
CREATE TRIGGER payment_provider_observations_immutable
  BEFORE UPDATE OR DELETE ON app.payment_provider_observations
  FOR EACH ROW EXECUTE FUNCTION app.deny_mutation();

