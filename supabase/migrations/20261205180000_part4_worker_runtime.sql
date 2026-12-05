-- Part 4 worker runtime: durable notification scheduling and explicit outbox leases.
-- Additive only; does not dispatch external payments or send customer messages.

ALTER TABLE app.outbox
  ADD COLUMN IF NOT EXISTS claimed_by text,
  ADD COLUMN IF NOT EXISTS last_attempt_at timestamptz,
  ADD COLUMN IF NOT EXISTS max_attempts integer NOT NULL DEFAULT 12
    CHECK (max_attempts BETWEEN 1 AND 100);

CREATE INDEX IF NOT EXISTS outbox_due_lease_idx
  ON app.outbox(next_attempt_at, locked_until, created_at)
  WHERE processed_at IS NULL;

ALTER TABLE app.notifications
  ADD COLUMN IF NOT EXISTS idempotency_key text,
  ADD COLUMN IF NOT EXISTS next_attempt_at timestamptz NOT NULL DEFAULT now(),
  ADD COLUMN IF NOT EXISTS locked_until timestamptz,
  ADD COLUMN IF NOT EXISTS delivered_at timestamptz,
  ADD COLUMN IF NOT EXISTS last_error_code text;

CREATE UNIQUE INDEX IF NOT EXISTS notifications_idempotency_idx
  ON app.notifications(idempotency_key)
  WHERE idempotency_key IS NOT NULL;

CREATE INDEX IF NOT EXISTS notifications_due_idx
  ON app.notifications(next_attempt_at, locked_until, created_at)
  WHERE status = 'queued';

-- A worker may lease outbox records, but cannot change event identity or rewrite payload.
CREATE OR REPLACE FUNCTION app.protect_outbox_identity() RETURNS trigger
LANGUAGE plpgsql AS $$
BEGIN
  IF NEW.id IS DISTINCT FROM OLD.id
     OR NEW.topic IS DISTINCT FROM OLD.topic
     OR NEW.aggregate_id IS DISTINCT FROM OLD.aggregate_id
     OR NEW.payload IS DISTINCT FROM OLD.payload
     OR NEW.created_at IS DISTINCT FROM OLD.created_at THEN
    RAISE EXCEPTION 'outbox event identity and payload are immutable' USING ERRCODE = '42501';
  END IF;
  RETURN NEW;
END $$;

DROP TRIGGER IF EXISTS outbox_identity_immutable ON app.outbox;
CREATE TRIGGER outbox_identity_immutable
  BEFORE UPDATE ON app.outbox
  FOR EACH ROW EXECUTE FUNCTION app.protect_outbox_identity();

-- The worker can read/lease/delete queue records and write dead letters.
GRANT SELECT, INSERT, UPDATE, DELETE ON app.outbox TO hygienic_worker;
GRANT SELECT, INSERT, UPDATE ON app.outbox_dead_letters TO hygienic_worker;
GRANT SELECT, INSERT, UPDATE ON app.notifications TO hygienic_worker;
