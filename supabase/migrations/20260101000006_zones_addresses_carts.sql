CREATE TABLE app.delivery_zones (
  id              uuid PRIMARY KEY DEFAULT gen_random_uuid(),
  slug            citext NOT NULL UNIQUE,
  name            text NOT NULL UNIQUE,
  division        text NOT NULL CHECK (division IN ('central','kawempe','makindye','nakawa','rubaga','wakiso')),
  fee_ugx         bigint NOT NULL CHECK (fee_ugx >= 0),
  free_above_ugx  bigint CHECK (free_above_ugx IS NULL OR free_above_ugx > 0),
  eta_minutes_min integer NOT NULL DEFAULT 60 CHECK (eta_minutes_min > 0),
  eta_minutes_max integer NOT NULL DEFAULT 180 CHECK (eta_minutes_max >= eta_minutes_min),
  cod_allowed     boolean NOT NULL DEFAULT true,
  is_active       boolean NOT NULL DEFAULT true
);

CREATE TABLE app.addresses (
  id              uuid PRIMARY KEY DEFAULT gen_random_uuid(),
  user_id         uuid NOT NULL REFERENCES app.profiles(id) ON DELETE CASCADE,
  zone_id         uuid NOT NULL REFERENCES app.delivery_zones(id),
  label           text NOT NULL DEFAULT 'Home' CHECK (char_length(label) BETWEEN 1 AND 40),
  recipient_name  text NOT NULL CHECK (char_length(recipient_name) BETWEEN 1 AND 80),
  recipient_phone_e164 text NOT NULL CHECK (recipient_phone_e164 ~ '^\+256[0-9]{9}$'),
  landmark        text NOT NULL CHECK (char_length(landmark) BETWEEN 3 AND 300),
  street_detail   text CHECK (char_length(street_detail) <= 300),
  lat             double precision,
  lng             double precision,
  is_default      boolean NOT NULL DEFAULT false,
  created_at      timestamptz NOT NULL DEFAULT now()
);
CREATE INDEX addresses_user_idx ON app.addresses(user_id);
CREATE UNIQUE INDEX addresses_one_default ON app.addresses(user_id) WHERE is_default;

CREATE TABLE app.carts (
  id              uuid PRIMARY KEY DEFAULT gen_random_uuid(),
  user_id         uuid REFERENCES app.profiles(id) ON DELETE CASCADE,
  anon_token_hash bytea UNIQUE,
  agent_id        uuid,                         -- set when an AI agent built this cart
  created_at      timestamptz NOT NULL DEFAULT now(),
  updated_at      timestamptz NOT NULL DEFAULT now(),
  CHECK (user_id IS NOT NULL OR anon_token_hash IS NOT NULL)
);
CREATE UNIQUE INDEX carts_user_unique ON app.carts(user_id) WHERE user_id IS NOT NULL AND agent_id IS NULL;
CREATE INDEX carts_stale_idx ON app.carts(updated_at);
CREATE TRIGGER carts_touch BEFORE UPDATE ON app.carts FOR EACH ROW EXECUTE FUNCTION app.touch_updated_at();

CREATE TABLE app.cart_items (
  cart_id         uuid NOT NULL REFERENCES app.carts(id) ON DELETE CASCADE,
  variant_id      uuid NOT NULL REFERENCES app.product_variants(id) ON DELETE CASCADE,
  qty             integer NOT NULL CHECK (qty BETWEEN 1 AND 50),
  added_at        timestamptz NOT NULL DEFAULT now(),
  PRIMARY KEY (cart_id, variant_id)
);