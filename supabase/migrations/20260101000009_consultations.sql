CREATE TYPE app.specialist_status AS ENUM ('pending_review','approved','suspended','rejected','closed');
CREATE TYPE app.consult_mode      AS ENUM ('chat','voice','video','in_person');
CREATE TYPE app.booking_status    AS ENUM ('pending_payment','confirmed','in_progress','completed','cancelled','no_show','refunded','failed');

CREATE TABLE app.specialists (
  id                 uuid PRIMARY KEY DEFAULT gen_random_uuid(),
  user_id            uuid NOT NULL UNIQUE REFERENCES app.profiles(id),
  slug               citext NOT NULL UNIQUE CHECK (slug ~ '^[a-z0-9](?:[a-z0-9-]{1,48}[a-z0-9])?$'),
  display_name       text NOT NULL CHECK (char_length(display_name) BETWEEN 2 AND 100),
  specialist_type    text NOT NULL CHECK (specialist_type IN (
                       'dentist','dental_hygienist','gynaecologist','midwife','nurse','dermatologist',
                       'optometrist','audiologist','ent_nurse','pharmacist','nutritionist','physiotherapist',
                       'occupational_therapist','trichologist','menstrual_health_educator',
                       'sexual_health_educator','wellbeing_counsellor','hygiene_advisor','continence_advisor')),
  scope_flag         text NOT NULL CHECK (scope_flag IN ('clinical','clinical_adjacent','educator','counsellor','advisor')),
  headline           text CHECK (char_length(headline) <= 160),
  bio                text CHECK (char_length(bio) <= 3000),
  languages          text[] NOT NULL DEFAULT '{en}',
  status             app.specialist_status NOT NULL DEFAULT 'pending_review',
  register_name      text,
  register_number    text,
  register_expires_on date,
  licence_doc_key    text,
  id_doc_key         text,
  indemnity_doc_key  text,
  safeguarding_doc_key text,
  photo_object_key   text,
  verified_by        uuid,
  verified_at        timestamptz,
  review_note        text,
  consult_modes      app.consult_mode[] NOT NULL DEFAULT '{chat}',
  commission_bps     integer NOT NULL DEFAULT 1500 CHECK (commission_bps BETWEEN 0 AND 5000),
  payout_phone_e164  text CHECK (payout_phone_e164 ~ '^\+256[0-9]{9}$'),
  payout_network     text CHECK (payout_network IN ('mtn','airtel')),
  in_person_address  text CHECK (char_length(in_person_address) <= 300),
  agent_visible      boolean NOT NULL DEFAULT true,
  created_at         timestamptz NOT NULL DEFAULT now(),
  updated_at         timestamptz NOT NULL DEFAULT now(),
  deleted_at         timestamptz
);
CREATE INDEX specialists_status_idx ON app.specialists(status) WHERE deleted_at IS NULL;
CREATE INDEX specialists_type_idx ON app.specialists(specialist_type) WHERE status = 'approved';
CREATE TRIGGER specialists_touch BEFORE UPDATE ON app.specialists FOR EACH ROW EXECUTE FUNCTION app.touch_updated_at();

ALTER TABLE app.payouts ADD CONSTRAINT payouts_specialist_fk FOREIGN KEY (specialist_id) REFERENCES app.specialists(id);
ALTER TABLE app.payout_destination_changes ADD CONSTRAINT pdc_specialist_fk FOREIGN KEY (specialist_id) REFERENCES app.specialists(id);

-- Verification fields cannot be self-edited.
CREATE OR REPLACE FUNCTION app.protect_specialist_verification() RETURNS trigger
LANGUAGE plpgsql AS $$
BEGIN
  IF NOT (app.is_admin() OR app.is_system()) AND (
      NEW.status IS DISTINCT FROM OLD.status
   OR NEW.verified_by IS DISTINCT FROM OLD.verified_by
   OR NEW.verified_at IS DISTINCT FROM OLD.verified_at
   OR NEW.scope_flag IS DISTINCT FROM OLD.scope_flag
   OR NEW.commission_bps IS DISTINCT FROM OLD.commission_bps
   OR NEW.payout_phone_e164 IS DISTINCT FROM OLD.payout_phone_e164
   OR NEW.payout_network IS DISTINCT FROM OLD.payout_network) THEN
    RAISE EXCEPTION 'verification, scope and payout fields are admin-controlled' USING ERRCODE = '42501';
  END IF;
  RETURN NEW;
END $$;
CREATE TRIGGER specialists_protect BEFORE UPDATE ON app.specialists FOR EACH ROW EXECUTE FUNCTION app.protect_specialist_verification();

CREATE TABLE app.specialist_categories (
  specialist_id uuid NOT NULL REFERENCES app.specialists(id) ON DELETE CASCADE,
  category_id   uuid NOT NULL REFERENCES app.categories(id),
  approved_by   uuid,
  PRIMARY KEY (specialist_id, category_id)
);

CREATE TABLE app.consult_services (
  id              uuid PRIMARY KEY DEFAULT gen_random_uuid(),
  specialist_id   uuid NOT NULL REFERENCES app.specialists(id) ON DELETE CASCADE,
  title           text NOT NULL CHECK (char_length(title) BETWEEN 2 AND 120),
  mode            app.consult_mode NOT NULL,
  duration_min    integer NOT NULL CHECK (duration_min BETWEEN 10 AND 120),
  price_ugx       bigint NOT NULL CHECK (price_ugx >= 0 AND price_ugx <= 50000000),
  is_free         boolean NOT NULL DEFAULT false,
  description     text CHECK (char_length(description) <= 2000),
  is_active       boolean NOT NULL DEFAULT true,
  created_at      timestamptz NOT NULL DEFAULT now(),
  CHECK ((is_free AND price_ugx = 0) OR (NOT is_free AND price_ugx >= 1000))
);
CREATE INDEX consult_services_specialist_idx ON app.consult_services(specialist_id) WHERE is_active;

CREATE TABLE app.availability_rules (
  id             uuid PRIMARY KEY DEFAULT gen_random_uuid(),
  specialist_id  uuid NOT NULL REFERENCES app.specialists(id) ON DELETE CASCADE,
  weekday        smallint NOT NULL CHECK (weekday BETWEEN 0 AND 6),   -- 0 = Monday
  start_minute   smallint NOT NULL CHECK (start_minute BETWEEN 0 AND 1439),
  end_minute     smallint NOT NULL CHECK (end_minute BETWEEN 1 AND 1440),
  timezone       text NOT NULL DEFAULT 'Africa/Kampala',
  CHECK (end_minute > start_minute)
);
CREATE INDEX availability_rules_specialist_idx ON app.availability_rules(specialist_id, weekday);

CREATE TABLE app.availability_exceptions (
  id             uuid PRIMARY KEY DEFAULT gen_random_uuid(),
  specialist_id  uuid NOT NULL REFERENCES app.specialists(id) ON DELETE CASCADE,
  on_date        date NOT NULL,
  is_available   boolean NOT NULL,
  start_minute   smallint CHECK (start_minute BETWEEN 0 AND 1439),
  end_minute     smallint CHECK (end_minute BETWEEN 1 AND 1440),
  reason         text CHECK (char_length(reason) <= 200),
  CHECK (start_minute IS NULL OR end_minute > start_minute)
);
CREATE INDEX availability_exceptions_idx ON app.availability_exceptions(specialist_id, on_date);

CREATE TABLE app.bookings (
  id                 uuid PRIMARY KEY DEFAULT gen_random_uuid(),
  booking_number     text NOT NULL UNIQUE CHECK (booking_number ~ '^CON-[A-HJ-NP-Z2-9]{6}$'),
  client_user_id     uuid NOT NULL REFERENCES app.profiles(id),
  specialist_id      uuid NOT NULL REFERENCES app.specialists(id),
  service_id         uuid NOT NULL REFERENCES app.consult_services(id),
  mode               app.consult_mode NOT NULL,
  status             app.booking_status NOT NULL DEFAULT 'pending_payment',
  category_id        uuid REFERENCES app.categories(id),
  sensitivity        app.sensitivity NOT NULL DEFAULT 'standard',
  scheduled_start    timestamptz,
  scheduled_end      timestamptz,
  price_ugx          bigint NOT NULL CHECK (price_ugx >= 0),
  commission_ugx     bigint NOT NULL CHECK (commission_ugx >= 0 AND commission_ugx <= price_ugx),
  specialist_net_ugx bigint NOT NULL CHECK (specialist_net_ugx = price_ugx - commission_ugx),
  payment_method     text NOT NULL CHECK (payment_method IN ('mtn_momo','airtel_money','free')),
  client_reason_cipher bytea,
  cipher_key_version smallint NOT NULL DEFAULT 1,
  in_person_location jsonb,
  age_confirmed      boolean NOT NULL DEFAULT false,
  guardian_user_id   uuid REFERENCES app.profiles(id),
  version            integer NOT NULL DEFAULT 1,
  created_at         timestamptz NOT NULL DEFAULT now(),
  confirmed_at       timestamptz,
  started_at         timestamptz,
  completed_at       timestamptz,
  cancelled_at       timestamptz,
  cancel_reason      text CHECK (char_length(cancel_reason) <= 300),
  no_show_by         text CHECK (no_show_by IN ('client','specialist')),
  CHECK ((scheduled_start IS NULL AND scheduled_end IS NULL) OR scheduled_end > scheduled_start),
  CHECK ((price_ugx = 0 AND payment_method = 'free') OR (price_ugx > 0 AND payment_method <> 'free'))
);
CREATE INDEX bookings_client_idx ON app.bookings(client_user_id, created_at DESC);
CREATE INDEX bookings_specialist_idx ON app.bookings(specialist_id, status, scheduled_start);
ALTER TABLE app.bookings
  ADD CONSTRAINT bookings_no_overlap
  EXCLUDE USING gist (specialist_id WITH =, tstzrange(scheduled_start, scheduled_end) WITH &&)
  WHERE (status IN ('confirmed','in_progress') AND scheduled_start IS NOT NULL);

ALTER TABLE app.payments ADD CONSTRAINT payments_booking_fk FOREIGN KEY (booking_id) REFERENCES app.bookings(id);

CREATE TABLE app.booking_transitions (
  from_status   app.booking_status NOT NULL,
  to_status     app.booking_status NOT NULL,
  allowed_roles text[] NOT NULL,
  PRIMARY KEY (from_status, to_status)
);
INSERT INTO app.booking_transitions VALUES
  ('pending_payment','confirmed',  '{system}'),
  ('pending_payment','cancelled',  '{shopper,ops_admin,system}'),
  ('pending_payment','failed',     '{system}'),
  ('confirmed','in_progress',      '{specialist,system}'),
  ('confirmed','cancelled',        '{shopper,specialist,ops_admin}'),
  ('confirmed','no_show',          '{specialist,ops_admin,system}'),
  ('in_progress','completed',      '{specialist,system}'),
  ('in_progress','cancelled',      '{ops_admin}'),
  ('completed','refunded',         '{finance_admin}'),
  ('cancelled','refunded',         '{finance_admin}'),
  ('no_show','refunded',           '{finance_admin}');

CREATE TABLE app.consult_messages (
  id             uuid PRIMARY KEY DEFAULT gen_random_uuid(),
  booking_id     uuid NOT NULL REFERENCES app.bookings(id) ON DELETE CASCADE,
  sender_user_id uuid NOT NULL REFERENCES app.profiles(id),
  sender_role    text NOT NULL CHECK (sender_role IN ('client','specialist','system')),
  body_cipher    bytea NOT NULL,
  cipher_key_version smallint NOT NULL DEFAULT 1,
  attachment_key text,      -- consult-attachments bucket: bookings/{booking_id}/{uuid}
  created_at     timestamptz NOT NULL DEFAULT now(),
  read_at        timestamptz,
  CHECK (attachment_key IS NULL OR attachment_key LIKE 'bookings/' || booking_id::text || '/%')
);
CREATE INDEX consult_messages_booking_idx ON app.consult_messages(booking_id, created_at);

CREATE TABLE app.consult_outcomes (
  booking_id            uuid PRIMARY KEY REFERENCES app.bookings(id) ON DELETE CASCADE,
  summary_cipher        bytea NOT NULL,
  self_care_plan_cipher bytea,
  cipher_key_version    smallint NOT NULL DEFAULT 1,
  referral_note         text CHECK (char_length(referral_note) <= 300),
  escalated             boolean NOT NULL DEFAULT false,
  product_suggestions   uuid[] NOT NULL DEFAULT '{}',
  created_at            timestamptz NOT NULL DEFAULT now()
);

CREATE TABLE app.consult_reviews (
  id             uuid PRIMARY KEY DEFAULT gen_random_uuid(),
  booking_id     uuid NOT NULL UNIQUE REFERENCES app.bookings(id),
  specialist_id  uuid NOT NULL REFERENCES app.specialists(id),
  client_user_id uuid NOT NULL REFERENCES app.profiles(id),
  rating         smallint NOT NULL CHECK (rating BETWEEN 1 AND 5),
  body           text CHECK (char_length(body) <= 1000),
  status         text NOT NULL DEFAULT 'published' CHECK (status IN ('published','hidden')),
  created_at     timestamptz NOT NULL DEFAULT now()
);

-- Admin access to consultation content is logged with a mandatory reason.
CREATE TABLE app.sensitive_access_log (
  id            bigserial PRIMARY KEY,
  accessed_at   timestamptz NOT NULL DEFAULT now(),
  admin_user_id uuid NOT NULL,
  booking_id    uuid NOT NULL,
  reason        text NOT NULL CHECK (char_length(reason) BETWEEN 10 AND 500),
  request_id    text
);
CREATE TRIGGER sensitive_access_immutable BEFORE UPDATE OR DELETE ON app.sensitive_access_log FOR EACH ROW EXECUTE FUNCTION app.deny_mutation();