-- Remove residual free-text consultation metadata from durable records.
-- Existing Part 3 data is not yet deployed; new content is encrypted by the API.
ALTER TABLE app.bookings
  ADD COLUMN cancel_reason_cipher bytea,
  ADD COLUMN cancel_reason_cipher_key_version smallint,
  ADD CONSTRAINT bookings_cancel_reason_cipher_pair
    CHECK (
      (cancel_reason_cipher IS NULL AND cancel_reason_cipher_key_version IS NULL)
      OR
      (cancel_reason_cipher IS NOT NULL AND cancel_reason_cipher_key_version BETWEEN 1 AND 9)
    );

ALTER TABLE app.bookings
  DROP COLUMN cancel_reason;

ALTER TABLE app.consult_outcomes
  ADD COLUMN referral_note_cipher bytea;

ALTER TABLE app.consult_outcomes
  DROP COLUMN referral_note;
