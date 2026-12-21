-- Shared service-provider identity and offering foundation.
-- This deliberately keeps commerce vendors separate from service providers.
-- Existing specialists are linked to provider identities without changing consultation booking semantics.

CREATE TYPE app.service_provider_kind AS ENUM ('individual', 'organisation');
CREATE TYPE app.service_provider_status AS ENUM ('pending_review', 'approved', 'suspended', 'rejected', 'closed');
CREATE TYPE app.service_provider_member_role AS ENUM ('owner', 'administrator', 'manager', 'staff');
CREATE TYPE app.service_provider_member_status AS ENUM ('active', 'suspended', 'removed');
CREATE TYPE app.service_offering_kind AS ENUM ('appointment', 'class', 'activity');
CREATE TYPE app.service_delivery_mode AS ENUM ('in_person', 'phone', 'chat', 'voice', 'video');
CREATE TYPE app.service_offering_status AS ENUM ('draft', 'published', 'paused', 'archived');

CREATE TABLE app.service_providers (
  id                 uuid PRIMARY KEY DEFAULT gen_random_uuid(),
  slug               citext NOT NULL UNIQUE CHECK (slug ~ '^[a-z0-9](?:[a-z0-9-]{1,48}[a-z0-9])?$'),
  provider_kind      app.service_provider_kind NOT NULL,
  display_name       text NOT NULL CHECK (char_length(display_name) BETWEEN 2 AND 120),
  summary            text CHECK (char_length(summary) <= 240),
  description        text CHECK (char_length(description) <= 4000),
  owner_user_id      uuid NOT NULL REFERENCES app.profiles(id),
  status             app.service_provider_status NOT NULL DEFAULT 'pending_review',
  public_phone_e164  text CHECK (public_phone_e164 IS NULL OR public_phone_e164 ~ '^\\+[1-9][0-9]{7,14}$'),
  public_email       citext,
  logo_object_key    text CHECK (logo_object_key IS NULL OR char_length(logo_object_key) <= 400),
  created_at         timestamptz NOT NULL DEFAULT now(),
  updated_at         timestamptz NOT NULL DEFAULT now(),
  deleted_at         timestamptz
);
CREATE INDEX service_providers_status_idx
  ON app.service_providers(status, display_name)
  WHERE deleted_at IS NULL;
CREATE INDEX service_providers_owner_idx
  ON app.service_providers(owner_user_id);
CREATE TRIGGER service_providers_touch
  BEFORE UPDATE ON app.service_providers
  FOR EACH ROW EXECUTE FUNCTION app.touch_updated_at();

CREATE TABLE app.service_provider_members (
  provider_id       uuid NOT NULL REFERENCES app.service_providers(id) ON DELETE CASCADE,
  user_id           uuid NOT NULL REFERENCES app.profiles(id) ON DELETE CASCADE,
  member_role       app.service_provider_member_role NOT NULL,
  status            app.service_provider_member_status NOT NULL DEFAULT 'active',
  invited_by        uuid REFERENCES app.profiles(id),
  created_at        timestamptz NOT NULL DEFAULT now(),
  updated_at        timestamptz NOT NULL DEFAULT now(),
  PRIMARY KEY (provider_id, user_id)
);
CREATE INDEX service_provider_members_user_idx
  ON app.service_provider_members(user_id, status);
CREATE TRIGGER service_provider_members_touch
  BEFORE UPDATE ON app.service_provider_members
  FOR EACH ROW EXECUTE FUNCTION app.touch_updated_at();

CREATE TABLE app.service_provider_locations (
  id                 uuid PRIMARY KEY DEFAULT gen_random_uuid(),
  provider_id        uuid NOT NULL REFERENCES app.service_providers(id) ON DELETE CASCADE,
  slug               citext NOT NULL CHECK (slug ~ '^[a-z0-9](?:[a-z0-9-]{1,48}[a-z0-9])?$'),
  name               text NOT NULL CHECK (char_length(name) BETWEEN 2 AND 100),
  address_line       text NOT NULL CHECK (char_length(address_line) BETWEEN 3 AND 300),
  area               text CHECK (char_length(area) <= 100),
  district           text CHECK (char_length(district) <= 100),
  region             text CHECK (char_length(region) <= 100),
  country_code       text NOT NULL DEFAULT 'UG' CHECK (country_code ~ '^[A-Z]{2}$'),
  latitude           double precision CHECK (latitude IS NULL OR latitude BETWEEN -90 AND 90),
  longitude          double precision CHECK (longitude IS NULL OR longitude BETWEEN -180 AND 180),
  public_phone_e164  text CHECK (public_phone_e164 IS NULL OR public_phone_e164 ~ '^\\+[1-9][0-9]{7,14}$'),
  timezone           text NOT NULL DEFAULT 'Africa/Kampala' CHECK (char_length(timezone) BETWEEN 1 AND 80),
  is_primary         boolean NOT NULL DEFAULT false,
  is_active          boolean NOT NULL DEFAULT true,
  created_at         timestamptz NOT NULL DEFAULT now(),
  updated_at         timestamptz NOT NULL DEFAULT now(),
  UNIQUE (provider_id, id),
  UNIQUE (provider_id, slug)
);
CREATE INDEX service_provider_locations_provider_idx
  ON app.service_provider_locations(provider_id, is_active);
CREATE UNIQUE INDEX service_provider_locations_one_primary
  ON app.service_provider_locations(provider_id)
  WHERE is_primary;
CREATE TRIGGER service_provider_locations_touch
  BEFORE UPDATE ON app.service_provider_locations
  FOR EACH ROW EXECUTE FUNCTION app.touch_updated_at();

CREATE TABLE app.service_offerings (
  id                         uuid PRIMARY KEY DEFAULT gen_random_uuid(),
  provider_id                uuid NOT NULL REFERENCES app.service_providers(id) ON DELETE CASCADE,
  location_id                uuid,
  source_consult_service_id  uuid UNIQUE REFERENCES app.consult_services(id) ON DELETE CASCADE,
  slug                       citext NOT NULL CHECK (slug ~ '^[a-z0-9](?:[a-z0-9-]{1,58}[a-z0-9])?$'),
  title                      text NOT NULL CHECK (char_length(title) BETWEEN 2 AND 140),
  offering_kind              app.service_offering_kind NOT NULL,
  summary                    text CHECK (char_length(summary) <= 240),
  description                text CHECK (char_length(description) <= 4000),
  delivery_mode              app.service_delivery_mode NOT NULL DEFAULT 'in_person',
  duration_minutes           integer NOT NULL CHECK (duration_minutes BETWEEN 5 AND 600),
  price_ugx                  bigint NOT NULL DEFAULT 0 CHECK (price_ugx >= 0 AND price_ugx <= 50000000),
  is_free                    boolean NOT NULL DEFAULT true,
  requires_booking           boolean NOT NULL DEFAULT true,
  capacity                   integer CHECK (capacity IS NULL OR capacity BETWEEN 1 AND 10000),
  publication_status         app.service_offering_status NOT NULL DEFAULT 'draft',
  created_by_user_id         uuid REFERENCES app.profiles(id),
  created_at                 timestamptz NOT NULL DEFAULT now(),
  updated_at                 timestamptz NOT NULL DEFAULT now(),
  published_at               timestamptz,
  UNIQUE (provider_id, slug),
  FOREIGN KEY (provider_id, location_id)
    REFERENCES app.service_provider_locations(provider_id, id)
    ON DELETE RESTRICT,
  CHECK ((is_free AND price_ugx = 0) OR (NOT is_free AND price_ugx >= 1000)),
  CHECK (source_consult_service_id IS NULL OR offering_kind = 'appointment')
);
CREATE INDEX service_offerings_provider_status_idx
  ON app.service_offerings(provider_id, publication_status, title);
CREATE INDEX service_offerings_location_idx
  ON app.service_offerings(provider_id, location_id)
  WHERE location_id IS NOT NULL;
CREATE TRIGGER service_offerings_touch
  BEFORE UPDATE ON app.service_offerings
  FOR EACH ROW EXECUTE FUNCTION app.touch_updated_at();

-- Existing specialists become individual service providers. Their IDs are retained as
-- provider IDs so the identity link is deterministic and no booking/payment references move.
ALTER TABLE app.specialists
  ADD COLUMN provider_id uuid;
INSERT INTO app.service_providers (
  id, slug, provider_kind, display_name, summary, description,
  owner_user_id, status, created_at, updated_at, deleted_at
)
SELECT
  s.id,
  s.slug::text,
  'individual'::app.service_provider_kind,
  s.display_name,
  s.headline,
  s.bio,
  s.user_id,
  CASE
    WHEN s.deleted_at IS NOT NULL THEN 'closed'::app.service_provider_status
    WHEN s.status = 'approved' THEN 'approved'::app.service_provider_status
    WHEN s.status = 'suspended' THEN 'suspended'::app.service_provider_status
    WHEN s.status = 'rejected' THEN 'rejected'::app.service_provider_status
    WHEN s.status = 'closed' THEN 'closed'::app.service_provider_status
    ELSE 'pending_review'::app.service_provider_status
  END,
  s.created_at,
  s.updated_at,
  s.deleted_at
FROM app.specialists s
ON CONFLICT (id) DO NOTHING;

UPDATE app.specialists SET provider_id = id WHERE provider_id IS NULL;
ALTER TABLE app.specialists
  ALTER COLUMN provider_id SET NOT NULL,
  ADD CONSTRAINT specialists_provider_id_key UNIQUE (provider_id),
  ADD CONSTRAINT specialists_provider_id_fk
    FOREIGN KEY (provider_id) REFERENCES app.service_providers(id) ON DELETE RESTRICT;

INSERT INTO app.service_provider_members(provider_id, user_id, member_role, status)
SELECT s.provider_id, s.user_id, 'owner', 'active'
FROM app.specialists s
ON CONFLICT (provider_id, user_id) DO NOTHING;

-- Preserve a specialist's existing in-person address as the first provider location.
INSERT INTO app.service_provider_locations (
  provider_id, slug, name, address_line, country_code, timezone, is_primary
)
SELECT
  s.provider_id, 'primary', 'Primary location', s.in_person_address,
  'UG', 'Africa/Kampala', true
FROM app.specialists s
WHERE char_length(trim(s.in_person_address)) BETWEEN 3 AND 300
ON CONFLICT (provider_id, slug) DO NOTHING;

-- Mirror existing consultation services into the shared public offering catalogue.
-- The source link keeps the legacy consultation workflow authoritative until it is migrated.
INSERT INTO app.service_offerings (
  provider_id, location_id, source_consult_service_id, slug, title,
  offering_kind, summary, description, delivery_mode, duration_minutes,
  price_ugx, is_free, requires_booking, publication_status,
  created_by_user_id, created_at, updated_at, published_at
)
SELECT
  s.provider_id,
  (SELECT l.id FROM app.service_provider_locations l
   WHERE l.provider_id = s.provider_id AND l.is_primary
   ORDER BY l.created_at LIMIT 1),
  cs.id,
  ('consultation-' || replace(cs.id::text, '-', '')),
  cs.title,
  'appointment'::app.service_offering_kind,
  left(cs.description, 240),
  cs.description,
  cs.mode::text::app.service_delivery_mode,
  cs.duration_min,
  cs.price_ugx,
  cs.is_free,
  true,
  CASE
    WHEN cs.is_active AND s.status = 'approved' AND s.deleted_at IS NULL THEN 'published'::app.service_offering_status
    WHEN cs.is_active THEN 'draft'::app.service_offering_status
    ELSE 'paused'::app.service_offering_status
  END,
  s.user_id,
  cs.created_at,
  cs.created_at,
  CASE WHEN cs.is_active AND s.status = 'approved' AND s.deleted_at IS NULL THEN cs.created_at ELSE NULL END
FROM app.consult_services cs
JOIN app.specialists s ON s.id = cs.specialist_id
ON CONFLICT (source_consult_service_id) DO NOTHING;

-- RLS helper functions use a fixed search path and bypass membership-table RLS internally.
CREATE OR REPLACE FUNCTION app.is_service_provider_member(p_provider_id uuid) RETURNS boolean
LANGUAGE sql STABLE SECURITY DEFINER SET search_path = pg_catalog, app, pg_temp AS $$
  SELECT EXISTS (
    SELECT 1
    FROM app.service_provider_members m
    WHERE m.provider_id = p_provider_id
      AND m.user_id = app.current_user_id()
      AND m.status = 'active'
  )
$$;

CREATE OR REPLACE FUNCTION app.can_manage_service_provider(p_provider_id uuid) RETURNS boolean
LANGUAGE sql STABLE SECURITY DEFINER SET search_path = pg_catalog, app, pg_temp AS $$
  SELECT app.is_admin() OR app.is_system() OR EXISTS (
    SELECT 1
    FROM app.service_provider_members m
    WHERE m.provider_id = p_provider_id
      AND m.user_id = app.current_user_id()
      AND m.status = 'active'
      AND m.member_role IN ('owner', 'administrator', 'manager')
  )
$$;

CREATE OR REPLACE FUNCTION app.can_admin_service_provider(p_provider_id uuid) RETURNS boolean
LANGUAGE sql STABLE SECURITY DEFINER SET search_path = pg_catalog, app, pg_temp AS $$
  SELECT app.is_admin() OR app.is_system() OR EXISTS (
    SELECT 1
    FROM app.service_provider_members m
    WHERE m.provider_id = p_provider_id
      AND m.user_id = app.current_user_id()
      AND m.status = 'active'
      AND m.member_role IN ('owner', 'administrator')
  )
$$;

-- A service-provider manager may update the linked specialist's public profile fields.
-- Specialist verification, scope and payout fields remain protected by their own trigger.
ALTER POLICY specialists_update ON app.specialists
USING (
  user_id = app.current_user_id()
  OR app.is_admin()
  OR app.is_system()
  OR app.can_manage_service_provider(provider_id)
)
WITH CHECK (
  user_id = app.current_user_id()
  OR app.is_admin()
  OR app.is_system()
  OR app.can_manage_service_provider(provider_id)
);

-- A specialist profile and its shared provider identity must stay aligned.
CREATE OR REPLACE FUNCTION app.bind_specialist_service_provider() RETURNS trigger
LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, app, pg_temp AS $$
DECLARE
  v_provider_status app.service_provider_status;
BEGIN
  IF TG_OP = 'INSERT' THEN
    NEW.provider_id := NEW.id;
    v_provider_status := CASE
      WHEN NEW.deleted_at IS NOT NULL THEN 'closed'::app.service_provider_status
      WHEN NEW.status = 'approved' THEN 'approved'::app.service_provider_status
      WHEN NEW.status = 'suspended' THEN 'suspended'::app.service_provider_status
      WHEN NEW.status = 'rejected' THEN 'rejected'::app.service_provider_status
      WHEN NEW.status = 'closed' THEN 'closed'::app.service_provider_status
      ELSE 'pending_review'::app.service_provider_status
    END;

    INSERT INTO app.service_providers (
      id, slug, provider_kind, display_name, summary, description,
      owner_user_id, status
    )
    VALUES (
      NEW.id, NEW.slug::text, 'individual', NEW.display_name, NEW.headline,
      NEW.bio, NEW.user_id, v_provider_status
    );

    INSERT INTO app.service_provider_members(provider_id, user_id, member_role, status)
    VALUES (NEW.id, NEW.user_id, 'owner', 'active');

    IF char_length(trim(NEW.in_person_address)) BETWEEN 3 AND 300 THEN
      INSERT INTO app.service_provider_locations (
        provider_id, slug, name, address_line, country_code, timezone, is_primary
      )
      VALUES (
        NEW.id, 'primary', 'Primary location', NEW.in_person_address,
        'UG', 'Africa/Kampala', true
      )
      ON CONFLICT (provider_id, slug) DO UPDATE
        SET address_line = EXCLUDED.address_line;
    END IF;
  ELSE
    IF NEW.provider_id IS DISTINCT FROM OLD.provider_id THEN
      RAISE EXCEPTION 'a specialist provider identity cannot be reassigned'
        USING ERRCODE = '42501';
    END IF;

    v_provider_status := CASE
      WHEN NEW.deleted_at IS NOT NULL THEN 'closed'::app.service_provider_status
      WHEN NEW.status = 'approved' THEN 'approved'::app.service_provider_status
      WHEN NEW.status = 'suspended' THEN 'suspended'::app.service_provider_status
      WHEN NEW.status = 'rejected' THEN 'rejected'::app.service_provider_status
      WHEN NEW.status = 'closed' THEN 'closed'::app.service_provider_status
      ELSE 'pending_review'::app.service_provider_status
    END;

    UPDATE app.service_providers
       SET slug = NEW.slug::text,
           display_name = NEW.display_name,
           summary = NEW.headline,
           description = NEW.bio,
           status = v_provider_status,
           deleted_at = NEW.deleted_at
     WHERE id = NEW.provider_id;

    IF char_length(trim(NEW.in_person_address)) BETWEEN 3 AND 300 THEN
      INSERT INTO app.service_provider_locations (
        provider_id, slug, name, address_line, country_code, timezone, is_primary
      )
      VALUES (
        NEW.provider_id, 'primary', 'Primary location', NEW.in_person_address,
        'UG', 'Africa/Kampala', true
      )
      ON CONFLICT (provider_id, slug) DO UPDATE
        SET address_line = EXCLUDED.address_line;
    END IF;

    UPDATE app.service_offerings so
       SET publication_status = CASE
         WHEN cs.is_active AND NEW.status = 'approved' AND NEW.deleted_at IS NULL THEN 'published'::app.service_offering_status
         WHEN cs.is_active THEN 'draft'::app.service_offering_status
         ELSE 'paused'::app.service_offering_status
       END,
       published_at = CASE
         WHEN cs.is_active AND NEW.status = 'approved' AND NEW.deleted_at IS NULL THEN COALESCE(so.published_at, now())
         ELSE NULL
       END
      FROM app.consult_services cs
     WHERE so.source_consult_service_id = cs.id
       AND so.provider_id = NEW.provider_id;
  END IF;

  RETURN NEW;
END $$;
CREATE TRIGGER specialists_service_provider_bind
  BEFORE INSERT OR UPDATE
  ON app.specialists
  FOR EACH ROW EXECUTE FUNCTION app.bind_specialist_service_provider();

CREATE OR REPLACE FUNCTION app.sync_consult_service_offering() RETURNS trigger
LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, app, pg_temp AS $$
DECLARE
  v_provider_id uuid;
  v_owner_user_id uuid;
  v_provider_status app.service_provider_status;
BEGIN
  IF TG_OP = 'DELETE' THEN
    DELETE FROM app.service_offerings
    WHERE source_consult_service_id = OLD.id;
    RETURN OLD;
  END IF;

  SELECT s.provider_id, s.user_id,
         CASE
           WHEN s.deleted_at IS NOT NULL THEN 'closed'::app.service_provider_status
           WHEN s.status = 'approved' THEN 'approved'::app.service_provider_status
           WHEN s.status = 'suspended' THEN 'suspended'::app.service_provider_status
           WHEN s.status = 'rejected' THEN 'rejected'::app.service_provider_status
           WHEN s.status = 'closed' THEN 'closed'::app.service_provider_status
           ELSE 'pending_review'::app.service_provider_status
         END
    INTO v_provider_id, v_owner_user_id, v_provider_status
    FROM app.specialists s
   WHERE s.id = NEW.specialist_id;

  IF v_provider_id IS NULL THEN
    RAISE EXCEPTION 'specialist service requires an attached service provider'
      USING ERRCODE = '23503';
  END IF;

  INSERT INTO app.service_offerings (
    provider_id, location_id, source_consult_service_id, slug, title,
    offering_kind, summary, description, delivery_mode, duration_minutes,
    price_ugx, is_free, requires_booking, publication_status,
    created_by_user_id, published_at
  )
  VALUES (
    v_provider_id,
    (SELECT l.id FROM app.service_provider_locations l
      WHERE l.provider_id = v_provider_id AND l.is_primary
      ORDER BY l.created_at LIMIT 1),
    NEW.id,
    ('consultation-' || replace(NEW.id::text, '-', '')),
    NEW.title,
    'appointment',
    left(NEW.description, 240),
    NEW.description,
    NEW.mode::text::app.service_delivery_mode,
    NEW.duration_min,
    NEW.price_ugx,
    NEW.is_free,
    true,
    CASE
      WHEN NEW.is_active AND v_provider_status = 'approved' THEN 'published'::app.service_offering_status
      WHEN NEW.is_active THEN 'draft'::app.service_offering_status
      ELSE 'paused'::app.service_offering_status
    END,
    v_owner_user_id,
    CASE WHEN NEW.is_active AND v_provider_status = 'approved' THEN now() ELSE NULL END
  )
  ON CONFLICT (source_consult_service_id) DO UPDATE
    SET provider_id = EXCLUDED.provider_id,
        location_id = EXCLUDED.location_id,
        title = EXCLUDED.title,
        summary = EXCLUDED.summary,
        description = EXCLUDED.description,
        delivery_mode = EXCLUDED.delivery_mode,
        duration_minutes = EXCLUDED.duration_minutes,
        price_ugx = EXCLUDED.price_ugx,
        is_free = EXCLUDED.is_free,
        publication_status = EXCLUDED.publication_status,
        published_at = CASE
          WHEN EXCLUDED.publication_status = 'published'
            THEN COALESCE(app.service_offerings.published_at, now())
          ELSE NULL
        END;

  RETURN NEW;
END $$;
CREATE TRIGGER consult_services_shared_offering
  AFTER INSERT OR UPDATE OR DELETE ON app.consult_services
  FOR EACH ROW EXECUTE FUNCTION app.sync_consult_service_offering();

-- New shared tables are protected independently of Supabase's broad authenticated role.
ALTER TABLE app.service_providers ENABLE ROW LEVEL SECURITY;
ALTER TABLE app.service_providers FORCE ROW LEVEL SECURITY;
ALTER TABLE app.service_provider_members ENABLE ROW LEVEL SECURITY;
ALTER TABLE app.service_provider_members FORCE ROW LEVEL SECURITY;
ALTER TABLE app.service_provider_locations ENABLE ROW LEVEL SECURITY;
ALTER TABLE app.service_provider_locations FORCE ROW LEVEL SECURITY;
ALTER TABLE app.service_offerings ENABLE ROW LEVEL SECURITY;
ALTER TABLE app.service_offerings FORCE ROW LEVEL SECURITY;

CREATE POLICY service_providers_read
ON app.service_providers FOR SELECT
USING (
  (status = 'approved' AND deleted_at IS NULL)
  OR owner_user_id = app.current_user_id()
  OR app.is_service_provider_member(id)
  OR app.is_admin()
  OR app.is_system()
);

CREATE POLICY service_providers_create
ON app.service_providers FOR INSERT
WITH CHECK (
  (owner_user_id = app.current_user_id() AND status = 'pending_review')
  OR app.is_admin()
  OR app.is_system()
);

CREATE POLICY service_providers_manage
ON app.service_providers FOR UPDATE
USING (app.can_manage_service_provider(id))
WITH CHECK (app.can_manage_service_provider(id));

CREATE POLICY service_provider_members_read
ON app.service_provider_members FOR SELECT
USING (
  user_id = app.current_user_id()
  OR app.is_service_provider_member(provider_id)
  OR app.is_admin()
  OR app.is_system()
);

CREATE POLICY service_provider_members_create
ON app.service_provider_members FOR INSERT
WITH CHECK (
  app.can_admin_service_provider(provider_id)
  OR (
    user_id = app.current_user_id()
    AND member_role = 'owner'
    AND status = 'active'
    AND EXISTS (
      SELECT 1 FROM app.service_providers p
      WHERE p.id = provider_id AND p.owner_user_id = app.current_user_id()
    )
  )
  OR app.is_system()
);

CREATE POLICY service_provider_members_manage
ON app.service_provider_members FOR UPDATE
USING (app.can_admin_service_provider(provider_id))
WITH CHECK (app.can_admin_service_provider(provider_id));

CREATE POLICY service_provider_members_remove
ON app.service_provider_members FOR DELETE
USING (app.can_admin_service_provider(provider_id));

CREATE POLICY service_provider_locations_read
ON app.service_provider_locations FOR SELECT
USING (
  (
    is_active
    AND EXISTS (
      SELECT 1 FROM app.service_providers p
      WHERE p.id = provider_id AND p.status = 'approved' AND p.deleted_at IS NULL
    )
  )
  OR app.is_service_provider_member(provider_id)
  OR app.is_admin()
  OR app.is_system()
);

CREATE POLICY service_provider_locations_manage
ON app.service_provider_locations FOR ALL
USING (app.can_manage_service_provider(provider_id))
WITH CHECK (app.can_manage_service_provider(provider_id));

CREATE POLICY service_offerings_read
ON app.service_offerings FOR SELECT
USING (
  (
    publication_status = 'published'
    AND EXISTS (
      SELECT 1 FROM app.service_providers p
      WHERE p.id = provider_id AND p.status = 'approved' AND p.deleted_at IS NULL
    )
  )
  OR app.is_service_provider_member(provider_id)
  OR app.is_admin()
  OR app.is_system()
);

CREATE POLICY service_offerings_manage
ON app.service_offerings FOR ALL
USING (
  source_consult_service_id IS NULL
  AND app.can_manage_service_provider(provider_id)
)
WITH CHECK (
  source_consult_service_id IS NULL
  AND app.can_manage_service_provider(provider_id)
);

CREATE OR REPLACE FUNCTION app.guard_service_offering_publication() RETURNS trigger
LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, app, pg_temp AS $pub$
BEGIN
  IF NEW.publication_status = 'published'
     AND NOT EXISTS (
       SELECT 1 FROM app.service_providers p
       WHERE p.id = NEW.provider_id
         AND p.status = 'approved'
         AND p.deleted_at IS NULL
     ) THEN
    RAISE EXCEPTION 'a service provider must be approved before publishing offerings'
      USING ERRCODE = '42501';
  END IF;
  RETURN NEW;
END $pub$;
CREATE TRIGGER service_offerings_publication_guard
  BEFORE INSERT OR UPDATE OF publication_status, provider_id
  ON app.service_offerings
  FOR EACH ROW EXECUTE FUNCTION app.guard_service_offering_publication();

-- Protect provider ownership and review outcomes from self-service changes.
CREATE OR REPLACE FUNCTION app.protect_service_provider_control_fields() RETURNS trigger
LANGUAGE plpgsql SET search_path = pg_catalog, app, pg_temp AS $$
BEGIN
  IF NOT (app.is_admin() OR app.is_system()) THEN
    IF NEW.owner_user_id IS DISTINCT FROM OLD.owner_user_id THEN
      RAISE EXCEPTION 'service provider ownership changes require an administrator'
        USING ERRCODE = '42501';
    END IF;
    IF NEW.provider_kind IS DISTINCT FROM OLD.provider_kind THEN
      RAISE EXCEPTION 'service provider kind cannot be changed after creation'
        USING ERRCODE = '42501';
    END IF;
    IF NEW.status IS DISTINCT FROM OLD.status THEN
      RAISE EXCEPTION 'service provider approval status is administrator-controlled'
        USING ERRCODE = '42501';
    END IF;
    IF NEW.deleted_at IS DISTINCT FROM OLD.deleted_at THEN
      RAISE EXCEPTION 'service provider archival requires an administrator'
        USING ERRCODE = '42501';
    END IF;
  END IF;
  RETURN NEW;
END $$;
CREATE TRIGGER service_providers_protect_control_fields
  BEFORE UPDATE ON app.service_providers
  FOR EACH ROW EXECUTE FUNCTION app.protect_service_provider_control_fields();

CREATE OR REPLACE FUNCTION app.protect_service_provider_owner_membership() RETURNS trigger
LANGUAGE plpgsql SET search_path = pg_catalog, app, pg_temp AS $member$
BEGIN
  IF NOT (app.is_admin() OR app.is_system())
     AND (
       (TG_OP = 'DELETE' AND OLD.member_role = 'owner')
       OR (TG_OP = 'UPDATE' AND (OLD.member_role = 'owner' OR NEW.member_role = 'owner'))
     ) THEN
    RAISE EXCEPTION 'provider ownership membership changes require an administrator'
      USING ERRCODE = '42501';
  END IF;
  IF TG_OP = 'DELETE' THEN
    RETURN OLD;
  END IF;
  RETURN NEW;
END $member$;
CREATE TRIGGER service_provider_members_protect_owner
  BEFORE UPDATE OR DELETE ON app.service_provider_members
  FOR EACH ROW EXECUTE FUNCTION app.protect_service_provider_owner_membership();

-- Direct Supabase Data API access is read-only and limited to public fields.
-- Internal ownership IDs and legacy consultation source links stay behind the Rust API.
REVOKE ALL ON
  app.service_providers,
  app.service_provider_members,
  app.service_provider_locations,
  app.service_offerings
FROM anon, authenticated;

GRANT SELECT (
  id, slug, provider_kind, display_name, summary, description, status,
  public_phone_e164, public_email, logo_object_key, created_at, updated_at
) ON app.service_providers TO anon, authenticated;

GRANT SELECT ON app.service_provider_members TO authenticated;

GRANT SELECT (
  id, provider_id, slug, name, address_line, area, district, region,
  country_code, latitude, longitude, public_phone_e164, timezone,
  is_primary, is_active, created_at, updated_at
) ON app.service_provider_locations TO anon, authenticated;

GRANT SELECT (
  id, provider_id, location_id, slug, title, offering_kind, summary,
  description, delivery_mode, duration_minutes, price_ugx, is_free,
  requires_booking, capacity, publication_status, created_at, updated_at,
  published_at
) ON app.service_offerings TO anon, authenticated;

-- All provider writes and complete internal reads go through the restricted API role.
GRANT SELECT, INSERT, UPDATE, DELETE ON
  app.service_providers,
  app.service_provider_members,
  app.service_provider_locations,
  app.service_offerings
TO hygienic_app;

GRANT EXECUTE ON FUNCTION
  app.is_service_provider_member(uuid),
  app.can_manage_service_provider(uuid),
  app.can_admin_service_provider(uuid)
TO anon, authenticated, hygienic_app, hygienic_worker;
