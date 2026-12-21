BEGIN;

-- Existing specialist records are adopted into the provider domain without changing their IDs.
SELECT set_config('app.user_id','00000000-0000-0000-0000-00000000000c',true);
SELECT set_config('app.role','specialist',true);
SELECT set_config('app.specialist_id','50000000-0000-0000-0000-00000000000a',true);

DO $$
DECLARE
  v_provider_id uuid;
BEGIN
  SELECT provider_id INTO v_provider_id
  FROM app.specialists
  WHERE id = '50000000-0000-0000-0000-00000000000a';

  IF v_provider_id IS DISTINCT FROM '50000000-0000-0000-0000-00000000000a'::uuid THEN
    RAISE EXCEPTION 'existing specialist was not linked to its stable provider identity';
  END IF;

  IF NOT EXISTS (
    SELECT 1 FROM app.service_provider_members
    WHERE provider_id = v_provider_id
      AND user_id = '00000000-0000-0000-0000-00000000000c'
      AND member_role = 'owner'
      AND status = 'active'
  ) THEN
    RAISE EXCEPTION 'existing specialist owner membership was not backfilled';
  END IF;

  IF NOT EXISTS (
    SELECT 1 FROM app.service_offerings
    WHERE source_consult_service_id = '51000000-0000-0000-0000-00000000000a'
      AND provider_id = v_provider_id
      AND publication_status = 'published'
  ) THEN
    RAISE EXCEPTION 'existing consultation service was not mirrored as a published shared offering';
  END IF;
END $$;

-- A new organisation can be created by its owner and receives an active owner membership.
SELECT set_config('app.user_id','00000000-0000-0000-0000-00000000000a',true);
SELECT set_config('app.role','shopper',true);
SELECT set_config('app.specialist_id','',true);

INSERT INTO app.service_providers (
  id, slug, provider_kind, display_name, summary, owner_user_id
)
VALUES (
  '70000000-0000-0000-0000-00000000000a',
  'foundation-provider-a',
  'organisation',
  'Foundation Provider A',
  'A synthetic service provider for isolation tests.',
  '00000000-0000-0000-0000-00000000000a'
);

INSERT INTO app.service_provider_members(provider_id, user_id, member_role, status)
VALUES (
  '70000000-0000-0000-0000-00000000000a',
  '00000000-0000-0000-0000-00000000000a',
  'owner',
  'active'
);

INSERT INTO app.service_provider_locations (
  id, provider_id, slug, name, address_line, area, district,
  country_code, timezone, is_primary
)
VALUES (
  '71000000-0000-0000-0000-00000000000a',
  '70000000-0000-0000-0000-00000000000a',
  'main-location',
  'Main location',
  'Synthetic test address, Kampala',
  'Central',
  'Kampala',
  'UG',
  'Africa/Kampala',
  true
);

INSERT INTO app.service_offerings (
  id, provider_id, location_id, slug, title, offering_kind,
  delivery_mode, duration_minutes, price_ugx, is_free,
  requires_booking, publication_status, created_by_user_id
)
VALUES
 (
  '72000000-0000-0000-0000-00000000000a',
  '70000000-0000-0000-0000-00000000000a',
  '71000000-0000-0000-0000-00000000000a',
  'private-appointment',
  'Private appointment',
  'appointment',
  'in_person',
  30,
  0,
  true,
  true,
  'draft',
  '00000000-0000-0000-0000-00000000000a'
 ),
 (
  '72000000-0000-0000-0000-00000000000b',
  '70000000-0000-0000-0000-00000000000a',
  '71000000-0000-0000-0000-00000000000a',
  'group-class',
  'Group class',
  'class',
  'in_person',
  60,
  15000,
  false,
  true,
  'draft',
  '00000000-0000-0000-0000-00000000000a'
 );

-- An ordinary provider owner cannot approve their own provider.
DO $$
BEGIN
  BEGIN
    UPDATE app.service_providers
       SET status = 'approved'
     WHERE id = '70000000-0000-0000-0000-00000000000a';
    RAISE EXCEPTION 'provider owner approved their own provider';
  EXCEPTION WHEN insufficient_privilege THEN
    NULL;
  END;
END $$;

-- A different user cannot see an unapproved provider or manage its private records.
SELECT set_config('app.user_id','00000000-0000-0000-0000-00000000000b',true);
SELECT set_config('app.role','shopper',true);

DO $$
DECLARE
  v_rows integer;
BEGIN
  IF EXISTS (
    SELECT 1 FROM app.service_providers
    WHERE id = '70000000-0000-0000-0000-00000000000a'
  ) THEN
    RAISE EXCEPTION 'unrelated user can read a pending provider';
  END IF;

  IF EXISTS (
    SELECT 1 FROM app.service_provider_locations
    WHERE provider_id = '70000000-0000-0000-0000-00000000000a'
  ) THEN
    RAISE EXCEPTION 'unrelated user can read private provider locations';
  END IF;

  UPDATE app.service_providers
     SET display_name = 'Unauthorised edit'
   WHERE id = '70000000-0000-0000-0000-00000000000a';
  GET DIAGNOSTICS v_rows = ROW_COUNT;
  IF v_rows <> 0 THEN
    RAISE EXCEPTION 'unrelated user updated another provider';
  END IF;

  BEGIN
    INSERT INTO app.service_provider_members(provider_id, user_id, member_role, status)
    VALUES (
      '70000000-0000-0000-0000-00000000000a',
      '00000000-0000-0000-0000-00000000000b',
      'owner',
      'active'
    );
    RAISE EXCEPTION 'unrelated user granted themselves provider ownership';
  EXCEPTION WHEN insufficient_privilege THEN
    NULL;
  END;
END $$;

-- Platform review approves the provider; publication is then possible for its owner.
SELECT set_config('app.user_id','',true);
SELECT set_config('app.role','system',true);
UPDATE app.service_providers
   SET status = 'approved'
 WHERE id = '70000000-0000-0000-0000-00000000000a';

SELECT set_config('app.user_id','00000000-0000-0000-0000-00000000000a',true);
SELECT set_config('app.role','shopper',true);
UPDATE app.service_offerings
   SET publication_status = 'published'
 WHERE id = '72000000-0000-0000-0000-00000000000b';

-- A public user can see the approved profile, active address and published offering,
-- but cannot see the provider's draft appointment.
SELECT set_config('app.user_id','00000000-0000-0000-0000-00000000000b',true);
SELECT set_config('app.role','shopper',true);

DO $$
BEGIN
  IF NOT EXISTS (
    SELECT 1 FROM app.service_providers
    WHERE id = '70000000-0000-0000-0000-00000000000a'
      AND status = 'approved'
  ) THEN
    RAISE EXCEPTION 'approved provider is not publicly visible';
  END IF;

  IF NOT EXISTS (
    SELECT 1 FROM app.service_provider_locations
    WHERE id = '71000000-0000-0000-0000-00000000000a'
  ) THEN
    RAISE EXCEPTION 'active location is not publicly visible';
  END IF;

  IF NOT EXISTS (
    SELECT 1 FROM app.service_offerings
    WHERE id = '72000000-0000-0000-0000-00000000000b'
      AND publication_status = 'published'
  ) THEN
    RAISE EXCEPTION 'published offering is not publicly visible';
  END IF;

  IF EXISTS (
    SELECT 1 FROM app.service_offerings
    WHERE id = '72000000-0000-0000-0000-00000000000a'
  ) THEN
    RAISE EXCEPTION 'draft offering is visible to the public';
  END IF;
END $$;

-- An owner can add a manager; the manager can then maintain offerings but not approvals.
SELECT set_config('app.user_id','00000000-0000-0000-0000-00000000000a',true);
SELECT set_config('app.role','shopper',true);
INSERT INTO app.service_provider_members(provider_id, user_id, member_role, status, invited_by)
VALUES (
  '70000000-0000-0000-0000-00000000000a',
  '00000000-0000-0000-0000-00000000000b',
  'manager',
  'active',
  '00000000-0000-0000-0000-00000000000a'
);

SELECT set_config('app.user_id','00000000-0000-0000-0000-00000000000b',true);
SELECT set_config('app.role','shopper',true);
UPDATE app.service_providers
   SET summary = 'Updated by an authorised manager.'
 WHERE id = '70000000-0000-0000-0000-00000000000a';

DO $$
BEGIN
  IF NOT EXISTS (
    SELECT 1 FROM app.service_providers
    WHERE id = '70000000-0000-0000-0000-00000000000a'
      AND summary = 'Updated by an authorised manager.'
      AND status = 'approved'
  ) THEN
    RAISE EXCEPTION 'active provider manager could not update provider profile';
  END IF;

  IF NOT EXISTS (
    SELECT 1 FROM app.service_provider_members
    WHERE provider_id = '70000000-0000-0000-0000-00000000000a'
      AND user_id = '00000000-0000-0000-0000-00000000000b'
      AND member_role = 'manager'
  ) THEN
    RAISE EXCEPTION 'provider manager cannot read their own active membership';
  END IF;
END $$;

-- A manager of an individual specialist-provider may maintain its public specialist profile.
SELECT set_config('app.user_id','00000000-0000-0000-0000-00000000000c',true);
SELECT set_config('app.role','specialist',true);
SELECT set_config('app.specialist_id','50000000-0000-0000-0000-00000000000a',true);
INSERT INTO app.service_provider_members(provider_id, user_id, member_role, status, invited_by)
VALUES (
  '50000000-0000-0000-0000-00000000000a',
  '00000000-0000-0000-0000-00000000000b',
  'manager',
  'active',
  '00000000-0000-0000-0000-00000000000c'
);

SELECT set_config('app.user_id','00000000-0000-0000-0000-00000000000b',true);
SELECT set_config('app.role','shopper',true);
SELECT set_config('app.specialist_id','',true);
UPDATE app.specialists
   SET headline = 'Updated by the provider manager'
 WHERE provider_id = '50000000-0000-0000-0000-00000000000a';

DO $$
BEGIN
  IF NOT EXISTS (
    SELECT 1 FROM app.service_providers
    WHERE id = '50000000-0000-0000-0000-00000000000a'
      AND summary = 'Updated by the provider manager'
  ) THEN
    RAISE EXCEPTION 'manager changes to specialist profile were not reflected in the shared provider identity';
  END IF;
END $$;

-- Consultation-service changes remain authoritative and are mirrored into the shared offering.
SELECT set_config('app.user_id','',true);
SELECT set_config('app.role','system',true);
UPDATE app.consult_services
   SET title = 'Updated test consultation A'
 WHERE id = '51000000-0000-0000-0000-00000000000a';

DO $$
BEGIN
  IF NOT EXISTS (
    SELECT 1 FROM app.service_offerings
    WHERE source_consult_service_id = '51000000-0000-0000-0000-00000000000a'
      AND title = 'Updated test consultation A'
      AND publication_status = 'published'
  ) THEN
    RAISE EXCEPTION 'legacy consultation offering did not stay synchronised';
  END IF;
END $$;

ROLLBACK;
