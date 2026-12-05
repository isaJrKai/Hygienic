-- Preserve the provider-reported amount and currency alongside the expected amount.
-- A mismatch is evidence for review, never a successful settlement.

ALTER TABLE app.payment_provider_observations
  ADD COLUMN expected_amount_ugx bigint,
  ADD COLUMN amount_matches boolean,
  ADD COLUMN observed_currency text;

UPDATE app.payment_provider_observations o
   SET expected_amount_ugx = p.amount_ugx,
       amount_matches = (o.amount_ugx = p.amount_ugx),
       observed_currency = 'UGX'
  FROM app.payments p
 WHERE p.id = o.payment_id;

ALTER TABLE app.payment_provider_observations
  ALTER COLUMN expected_amount_ugx SET NOT NULL,
  ALTER COLUMN amount_matches SET NOT NULL,
  ALTER COLUMN observed_currency SET NOT NULL,
  ADD CONSTRAINT payment_observations_expected_amount_positive
    CHECK (expected_amount_ugx > 0),
  ADD CONSTRAINT payment_observations_currency_format
    CHECK (char_length(observed_currency) = 3);
