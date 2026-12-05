-- AI shopping agents act on behalf of a human user through scoped, revocable tokens.
-- Every agent action is logged. Money-moving actions require either an explicit scope
-- and a per-order limit, or a human confirmation step.

CREATE TABLE app.agents (
  id              uuid PRIMARY KEY DEFAULT gen_random_uuid(),
  owner_user_id   uuid NOT NULL REFERENCES app.profiles(id) ON DELETE CASCADE,
  name            text NOT NULL CHECK (char_length(name) BETWEEN 2 AND 80),
  client_id       text NOT NULL UNIQUE,                 -- public identifier
  token_hash      bytea NOT NULL UNIQUE,                -- sha256 of the bearer secret
  scopes          text[] NOT NULL DEFAULT '{catalogue:read}',
  -- allowed: catalogue:read, cart:write, quote:read, order:create, order:read, booking:create, booking:read
  per_order_limit_ugx   bigint NOT NULL DEFAULT 0 CHECK (per_order_limit_ugx >= 0),
  daily_limit_ugx       bigint NOT NULL DEFAULT 0 CHECK (daily_limit_ugx >= 0),
  requires_confirmation boolean NOT NULL DEFAULT true,  -- human must confirm before money moves
  allowed_payment_methods text[] NOT NULL DEFAULT '{cash_on_delivery}',
  status          text NOT NULL DEFAULT 'active' CHECK (status IN ('active','revoked','suspended')),
  last_used_at    timestamptz,
  expires_at      timestamptz NOT NULL,
  created_at      timestamptz NOT NULL DEFAULT now(),
  revoked_at      timestamptz,
  CHECK (scopes <@ ARRAY['catalogue:read','cart:write','quote:read','order:create','order:read','booking:create','booking:read']::text[])
);
CREATE INDEX agents_owner_idx ON app.agents(owner_user_id) WHERE status = 'active';

-- A quote freezes prices, stock availability and fees for a short window so an agent
-- can present an exact total to its human before committing.
CREATE TABLE app.quotes (
  id              uuid PRIMARY KEY DEFAULT gen_random_uuid(),
  cart_id         uuid NOT NULL REFERENCES app.carts(id) ON DELETE CASCADE,
  user_id         uuid NOT NULL REFERENCES app.profiles(id),
  agent_id        uuid REFERENCES app.agents(id),
  address_id      uuid NOT NULL REFERENCES app.addresses(id),
  payment_method  text NOT NULL CHECK (payment_method IN ('mtn_momo','airtel_money','cash_on_delivery')),
  lines           jsonb NOT NULL,          -- [{variant_id, vendor_id, qty, unit_price_ugx, line_total_ugx}]
  per_vendor      jsonb NOT NULL,          -- [{vendor_id, subtotal_ugx, delivery_fee_ugx, total_ugx}]
  grand_total_ugx bigint NOT NULL CHECK (grand_total_ugx >= 0),
  status          text NOT NULL DEFAULT 'open' CHECK (status IN ('open','confirmed','expired','consumed','cancelled')),
  requires_human_confirmation boolean NOT NULL DEFAULT true,
  confirmed_by_user_at timestamptz,
  expires_at      timestamptz NOT NULL,
  consumed_order_ids uuid[] NOT NULL DEFAULT '{}',
  created_at      timestamptz NOT NULL DEFAULT now()
);
CREATE INDEX quotes_user_idx ON app.quotes(user_id, created_at DESC);
CREATE INDEX quotes_open_idx ON app.quotes(expires_at) WHERE status = 'open';

-- Full action trail for agents (separate from audit_log for query simplicity).
CREATE TABLE app.agent_actions (
  id              bigserial PRIMARY KEY,
  occurred_at     timestamptz NOT NULL DEFAULT now(),
  agent_id        uuid NOT NULL REFERENCES app.agents(id),
  owner_user_id   uuid NOT NULL,
  action          text NOT NULL,            -- catalogue.search, cart.add, quote.create, order.place ...
  entity_type     text,
  entity_id       uuid,
  amount_ugx      bigint,
  outcome         text NOT NULL CHECK (outcome IN ('ok','denied','needs_confirmation','error')),
  detail          jsonb,
  request_id      text
);
CREATE INDEX agent_actions_agent_idx ON app.agent_actions(agent_id, occurred_at DESC);
CREATE TRIGGER agent_actions_immutable BEFORE UPDATE OR DELETE ON app.agent_actions FOR EACH ROW EXECUTE FUNCTION app.deny_mutation();

-- Daily spend per agent, maintained by the API inside the order transaction.
CREATE TABLE app.agent_daily_spend (
  agent_id    uuid NOT NULL REFERENCES app.agents(id) ON DELETE CASCADE,
  on_date     date NOT NULL,
  spent_ugx   bigint NOT NULL DEFAULT 0 CHECK (spent_ugx >= 0),
  PRIMARY KEY (agent_id, on_date)
);

-- Machine-readable catalogue view for agents and feeds. Only approved vendors, active products,
-- active variants, and only where both vendor and product opted in to agent visibility.
CREATE OR REPLACE VIEW app.agent_catalogue AS
SELECT p.id AS product_id,
       p.slug AS product_slug,
       p.name,
       p.brand,
       p.description,
       p.attributes,
       c.slug AS category_slug,
       c.sensitivity,
       c.age_scope,
       d.slug AS domain_slug,
       v.id AS vendor_id,
       v.slug AS vendor_slug,
       v.name AS vendor_name,
       v.division,
       pv.id AS variant_id,
       pv.sku,
       pv.label,
       pv.price_ugx,
       pv.compare_at_ugx,
       GREATEST(pv.stock_qty - pv.reserved_qty, 0) AS available_qty,
       (SELECT object_key FROM app.product_images i WHERE i.product_id = p.id ORDER BY i.sort_order LIMIT 1) AS image_key,
       p.updated_at
  FROM app.products p
  JOIN app.product_variants pv ON pv.product_id = p.id AND pv.is_active
  JOIN app.vendors v ON v.id = p.vendor_id AND v.status = 'approved' AND v.deleted_at IS NULL AND v.agent_visible
  JOIN app.categories c ON c.id = p.category_id AND c.is_active
  JOIN app.hygiene_domains d ON d.id = c.domain_id
 WHERE p.status = 'active' AND p.deleted_at IS NULL AND p.agent_visible;