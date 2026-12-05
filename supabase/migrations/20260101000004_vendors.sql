CREATE TABLE app.vendors (
  id              uuid PRIMARY KEY DEFAULT gen_random_uuid(),
  slug            citext NOT NULL UNIQUE CHECK (slug ~ '^[a-z0-9](?:[a-z0-9-]{1,48}[a-z0-9])?$'),
  name            text NOT NULL CHECK (char_length(name) BETWEEN 2 AND 100),
  tagline         text CHECK (char_length(tagline) <= 140),
  description     text CHECK (char_length(description) <= 2000),
  owner_user_id   uuid NOT NULL REFERENCES app.profiles(id),
  status          text NOT NULL DEFAULT 'pending_review'
                  CHECK (status IN ('pending_review','approved','suspended','rejected','closed')),
  division        text NOT NULL CHECK (division IN ('central','kawempe','makindye','nakawa','rubaga','wakiso')),
  pickup_address  text NOT NULL CHECK (char_length(pickup_address) BETWEEN 5 AND 300),
  pickup_lat      double precision CHECK (pickup_lat IS NULL OR pickup_lat BETWEEN -1.5 AND 1.5),
  pickup_lng      double precision CHECK (pickup_lng IS NULL OR pickup_lng BETWEEN 29.5 AND 35.5),
  contact_phone_e164 text CHECK (contact_phone_e164 ~ '^\+256[0-9]{9}$'),
  payout_phone_e164 text CHECK (payout_phone_e164 ~ '^\+256[0-9]{9}$'),
  payout_network  text CHECK (payout_network IN ('mtn','airtel')),
  commission_bps  integer NOT NULL DEFAULT 1000 CHECK (commission_bps BETWEEN 0 AND 5000),
  logo_object_key text,
  trading_licence_doc_key text,
  owner_id_doc_key text,
  reviewed_by     uuid,
  reviewed_at     timestamptz,
  review_note     text,
  agent_visible   boolean NOT NULL DEFAULT true,    -- vendor opts out of AI agent discovery
  created_at      timestamptz NOT NULL DEFAULT now(),
  updated_at      timestamptz NOT NULL DEFAULT now(),
  deleted_at      timestamptz
);
CREATE INDEX vendors_status_idx ON app.vendors(status) WHERE deleted_at IS NULL;
CREATE INDEX vendors_owner_idx ON app.vendors(owner_user_id);
CREATE TRIGGER vendors_touch BEFORE UPDATE ON app.vendors FOR EACH ROW EXECUTE FUNCTION app.touch_updated_at();

CREATE TABLE app.vendor_members (
  vendor_id       uuid NOT NULL REFERENCES app.vendors(id) ON DELETE CASCADE,
  user_id         uuid NOT NULL REFERENCES app.profiles(id) ON DELETE CASCADE,
  member_role     text NOT NULL CHECK (member_role IN ('owner','manager','stock_clerk','order_handler')),
  created_at      timestamptz NOT NULL DEFAULT now(),
  PRIMARY KEY (vendor_id, user_id)
);
CREATE INDEX vendor_members_user_idx ON app.vendor_members(user_id);

-- Payout destination changes are security-sensitive: record every change.
CREATE TABLE app.payout_destination_changes (
  id              bigserial PRIMARY KEY,
  vendor_id       uuid REFERENCES app.vendors(id),
  specialist_id   uuid,
  old_phone_e164  text,
  new_phone_e164  text NOT NULL,
  new_network     text NOT NULL CHECK (new_network IN ('mtn','airtel')),
  requested_by    uuid NOT NULL,
  approved_by     uuid,
  status          text NOT NULL DEFAULT 'pending' CHECK (status IN ('pending','approved','rejected')),
  requested_at    timestamptz NOT NULL DEFAULT now(),
  decided_at      timestamptz,
  CHECK (num_nonnulls(vendor_id, specialist_id) = 1)
);
