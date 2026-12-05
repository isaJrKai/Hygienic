CREATE TABLE app.audit_log (
  id              bigserial PRIMARY KEY,
  occurred_at     timestamptz NOT NULL DEFAULT now(),
  actor_user_id   uuid,                       -- no FK: history outlives accounts
  actor_role      text NOT NULL,
  agent_id        uuid,                       -- set when an AI agent acted
  vendor_id       uuid,
  specialist_id   uuid,
  action          text NOT NULL,
  entity_type     text NOT NULL,
  entity_id       uuid,
  reason          text,                       -- required for admin access to sensitive data
  before          jsonb,
  after           jsonb,
  request_id      text,
  ip_hash         bytea
);
CREATE INDEX audit_entity_idx ON app.audit_log(entity_type, entity_id);
CREATE INDEX audit_vendor_time_idx ON app.audit_log(vendor_id, occurred_at DESC) WHERE vendor_id IS NOT NULL;
CREATE INDEX audit_actor_time_idx ON app.audit_log(actor_user_id, occurred_at DESC) WHERE actor_user_id IS NOT NULL;

-- Immutable: block UPDATE/DELETE at trigger level too, in case grants are ever loosened.
CREATE OR REPLACE FUNCTION app.deny_mutation() RETURNS trigger
LANGUAGE plpgsql AS $$
BEGIN
  RAISE EXCEPTION '% rows are immutable', TG_TABLE_NAME USING ERRCODE = '42501';
END $$;
CREATE TRIGGER audit_log_immutable BEFORE UPDATE OR DELETE ON app.audit_log FOR EACH ROW EXECUTE FUNCTION app.deny_mutation();

-- app.audit is defined in migration 0011 after its context helper dependencies exist.
-- Transactional outbox.
CREATE TABLE app.outbox (
  id              bigserial PRIMARY KEY,
  created_at      timestamptz NOT NULL DEFAULT now(),
  topic           text NOT NULL,
  aggregate_id    uuid NOT NULL,
  payload         jsonb NOT NULL,
  attempts        integer NOT NULL DEFAULT 0,
  next_attempt_at timestamptz NOT NULL DEFAULT now(),
  locked_until    timestamptz,
  processed_at    timestamptz,
  last_error      text
);
CREATE INDEX outbox_ready_idx ON app.outbox(next_attempt_at) WHERE processed_at IS NULL;

CREATE TABLE app.outbox_dead_letters (
  id              bigint PRIMARY KEY,
  topic           text NOT NULL,
  aggregate_id    uuid NOT NULL,
  payload         jsonb NOT NULL,
  attempts        integer NOT NULL,
  last_error      text,
  moved_at        timestamptz NOT NULL DEFAULT now(),
  resolved_at     timestamptz
);

CREATE OR REPLACE FUNCTION app.emit(p_topic text, p_aggregate_id uuid, p_payload jsonb) RETURNS void
LANGUAGE sql AS $$
  INSERT INTO app.outbox (topic, aggregate_id, payload) VALUES (p_topic, p_aggregate_id, p_payload)
$$;

-- Idempotency keys for all state-changing client and agent requests.
CREATE TABLE app.idempotency_keys (
  scope           text NOT NULL,              -- 'user:<uuid>' or 'agent:<uuid>'
  key             text NOT NULL CHECK (char_length(key) BETWEEN 8 AND 128),
  request_hash    bytea NOT NULL,
  response_status smallint,
  response_body   jsonb,
  created_at      timestamptz NOT NULL DEFAULT now(),
  PRIMARY KEY (scope, key)
);
CREATE INDEX idempotency_expiry_idx ON app.idempotency_keys(created_at);

-- Notifications ledger (delivery is done by workers).
CREATE TABLE app.notifications (
  id              uuid PRIMARY KEY DEFAULT gen_random_uuid(),
  user_id         uuid NOT NULL REFERENCES app.profiles(id) ON DELETE CASCADE,
  channel         text NOT NULL CHECK (channel IN ('sms','whatsapp','in_app')),
  template        text NOT NULL,
  payload         jsonb NOT NULL,             -- MUST NOT contain product names or health context
  status          text NOT NULL DEFAULT 'queued' CHECK (status IN ('queued','sent','delivered','failed')),
  provider_ref    text,
  attempts        integer NOT NULL DEFAULT 0,
  created_at      timestamptz NOT NULL DEFAULT now(),
  sent_at         timestamptz,
  last_error      text
);
CREATE INDEX notifications_user_idx ON app.notifications(user_id, created_at DESC);
CREATE INDEX notifications_queued_idx ON app.notifications(created_at) WHERE status = 'queued';
