CREATE TYPE app.sensitivity AS ENUM ('standard','intimate','clinical','minor_sensitive');
CREATE TYPE app.age_scope   AS ENUM ('all','adult_only','teen','child','elderly');
CREATE TYPE app.reg_flag    AS ENUM ('none','nda_review','unbs_standard','age_gated');

CREATE TABLE app.hygiene_domains (
  id         uuid PRIMARY KEY DEFAULT gen_random_uuid(),
  slug       citext NOT NULL UNIQUE,
  name       text NOT NULL,
  name_lg    text,
  icon       text NOT NULL DEFAULT 'sparkle',   -- icon name in the storefront icon set
  blurb      text,
  sort_order integer NOT NULL DEFAULT 0
);

CREATE TABLE app.categories (
  id                  uuid PRIMARY KEY DEFAULT gen_random_uuid(),
  parent_id           uuid REFERENCES app.categories(id),
  domain_id           uuid NOT NULL REFERENCES app.hygiene_domains(id),
  slug                citext NOT NULL UNIQUE,
  name                text NOT NULL,
  name_lg             text,
  sensitivity         app.sensitivity NOT NULL DEFAULT 'standard',
  age_scope           app.age_scope   NOT NULL DEFAULT 'all',
  allows_products     boolean NOT NULL DEFAULT true,
  allows_consultation boolean NOT NULL DEFAULT false,
  restricted          boolean NOT NULL DEFAULT false,
  regulatory_flag     app.reg_flag    NOT NULL DEFAULT 'none',
  sort_order          integer NOT NULL DEFAULT 0,
  is_active           boolean NOT NULL DEFAULT true
);
CREATE INDEX categories_domain_idx ON app.categories(domain_id, sort_order);

CREATE TABLE app.products (
  id              uuid PRIMARY KEY DEFAULT gen_random_uuid(),
  vendor_id       uuid NOT NULL REFERENCES app.vendors(id),
  category_id     uuid NOT NULL REFERENCES app.categories(id),
  slug            citext NOT NULL,
  name            text NOT NULL CHECK (char_length(name) BETWEEN 2 AND 140),
  brand           text CHECK (char_length(brand) <= 80),
  description     text CHECK (char_length(description) <= 5000),
  ingredients     text CHECK (char_length(ingredients) <= 3000),
  usage_notes     text CHECK (char_length(usage_notes) <= 2000),
  attributes      jsonb NOT NULL DEFAULT '{}'::jsonb,   -- {"scent":"lavender","size_ml":250,...}
  status          text NOT NULL DEFAULT 'draft'
                  CHECK (status IN ('draft','pending_review','active','rejected','archived')),
  review_note     text,
  agent_visible   boolean NOT NULL DEFAULT true,
  search_vector   tsvector GENERATED ALWAYS AS (
                    setweight(to_tsvector('simple', coalesce(name,'')), 'A') ||
                    setweight(to_tsvector('simple', coalesce(brand,'')), 'B') ||
                    setweight(to_tsvector('simple', coalesce(description,'')), 'C')
                  ) STORED,
  created_at      timestamptz NOT NULL DEFAULT now(),
  updated_at      timestamptz NOT NULL DEFAULT now(),
  deleted_at      timestamptz,
  UNIQUE (vendor_id, slug)
);
CREATE INDEX products_vendor_idx ON app.products(vendor_id);
CREATE INDEX products_active_cat_idx ON app.products(category_id) WHERE status = 'active' AND deleted_at IS NULL;
CREATE INDEX products_search_idx ON app.products USING gin(search_vector);
CREATE INDEX products_name_trgm_idx ON app.products USING gin(name gin_trgm_ops);
CREATE TRIGGER products_touch BEFORE UPDATE ON app.products FOR EACH ROW EXECUTE FUNCTION app.touch_updated_at();

-- Restricted categories can never be published without admin review.
CREATE OR REPLACE FUNCTION app.enforce_restricted_publish() RETURNS trigger
LANGUAGE plpgsql AS $$
DECLARE v_restricted boolean; v_allows boolean;
BEGIN
  SELECT restricted, allows_products INTO v_restricted, v_allows FROM app.categories WHERE id = NEW.category_id;
  IF NOT v_allows THEN
    RAISE EXCEPTION 'category does not allow products' USING ERRCODE = '23514';
  END IF;
  IF NEW.status = 'active' AND v_restricted AND NOT (app.is_admin() OR app.is_system()) THEN
    RAISE EXCEPTION 'restricted category products require admin approval' USING ERRCODE = '42501';
  END IF;
  RETURN NEW;
END $$;
CREATE TRIGGER products_restricted BEFORE INSERT OR UPDATE OF status, category_id ON app.products
  FOR EACH ROW EXECUTE FUNCTION app.enforce_restricted_publish();

CREATE TABLE app.product_variants (
  id              uuid PRIMARY KEY DEFAULT gen_random_uuid(),
  product_id      uuid NOT NULL REFERENCES app.products(id) ON DELETE CASCADE,
  vendor_id       uuid NOT NULL REFERENCES app.vendors(id),
  sku             text NOT NULL CHECK (char_length(sku) BETWEEN 1 AND 64),
  label           text NOT NULL CHECK (char_length(label) BETWEEN 1 AND 80),
  price_ugx       bigint NOT NULL CHECK (price_ugx >= 100 AND price_ugx <= 50000000),
  compare_at_ugx  bigint CHECK (compare_at_ugx IS NULL OR compare_at_ugx > price_ugx),
  stock_qty       integer NOT NULL DEFAULT 0 CHECK (stock_qty >= 0),
  reserved_qty    integer NOT NULL DEFAULT 0 CHECK (reserved_qty >= 0 AND reserved_qty <= stock_qty),
  low_stock_threshold integer NOT NULL DEFAULT 5 CHECK (low_stock_threshold >= 0),
  weight_grams    integer CHECK (weight_grams IS NULL OR weight_grams > 0),
  barcode         text CHECK (barcode IS NULL OR barcode ~ '^[0-9]{8,14}$'),
  expiry_date     date,
  batch_number    text CHECK (batch_number IS NULL OR char_length(batch_number) <= 64),
  is_active       boolean NOT NULL DEFAULT true,
  created_at      timestamptz NOT NULL DEFAULT now(),
  updated_at      timestamptz NOT NULL DEFAULT now(),
  UNIQUE (vendor_id, sku)
);
CREATE INDEX variants_product_idx ON app.product_variants(product_id);
CREATE TRIGGER variants_touch BEFORE UPDATE ON app.product_variants FOR EACH ROW EXECUTE FUNCTION app.touch_updated_at();

-- vendor_id on a variant must match its product's vendor.
CREATE OR REPLACE FUNCTION app.variant_vendor_matches() RETURNS trigger
LANGUAGE plpgsql AS $$
BEGIN
  IF NEW.vendor_id <> (SELECT vendor_id FROM app.products WHERE id = NEW.product_id) THEN
    RAISE EXCEPTION 'variant vendor must match product vendor' USING ERRCODE = '23514';
  END IF;
  RETURN NEW;
END $$;
CREATE TRIGGER variants_vendor_check BEFORE INSERT OR UPDATE OF vendor_id, product_id ON app.product_variants
  FOR EACH ROW EXECUTE FUNCTION app.variant_vendor_matches();

CREATE TABLE app.product_images (
  id              uuid PRIMARY KEY DEFAULT gen_random_uuid(),
  product_id      uuid NOT NULL REFERENCES app.products(id) ON DELETE CASCADE,
  vendor_id       uuid NOT NULL REFERENCES app.vendors(id),
  object_key      text NOT NULL UNIQUE,    -- product-media bucket: vendors/{vendor_id}/products/{product_id}/{uuid}.webp
  alt_text        text NOT NULL CHECK (char_length(alt_text) BETWEEN 1 AND 200),
  width_px        integer NOT NULL CHECK (width_px BETWEEN 1 AND 4000),
  height_px       integer NOT NULL CHECK (height_px BETWEEN 1 AND 4000),
  bytes           integer NOT NULL CHECK (bytes BETWEEN 1 AND 2097152),
  sort_order      integer NOT NULL DEFAULT 0,
  created_at      timestamptz NOT NULL DEFAULT now(),
  CHECK (object_key LIKE 'vendors/' || vendor_id::text || '/products/' || product_id::text || '/%')
);
CREATE INDEX product_images_product_idx ON app.product_images(product_id, sort_order);

CREATE TABLE app.inventory_movements (
  id              bigserial PRIMARY KEY,
  variant_id      uuid NOT NULL REFERENCES app.product_variants(id),
  vendor_id       uuid NOT NULL REFERENCES app.vendors(id),
  delta           integer NOT NULL CHECK (delta <> 0),
  reason          text NOT NULL CHECK (reason IN ('restock','sale','cancel_release','adjustment','damage','return','expired')),
  order_id        uuid,
  actor_user_id   uuid,
  note            text CHECK (char_length(note) <= 300),
  created_at      timestamptz NOT NULL DEFAULT now()
);
CREATE INDEX inv_mov_variant_idx ON app.inventory_movements(variant_id, created_at DESC);
CREATE TRIGGER inv_mov_immutable BEFORE UPDATE OR DELETE ON app.inventory_movements FOR EACH ROW EXECUTE FUNCTION app.deny_mutation();