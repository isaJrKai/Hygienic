-- Profiles mirror auth.users one-to-one. Supabase Auth owns credentials and OTP.
CREATE TABLE app.profiles (
  id              uuid PRIMARY KEY REFERENCES auth.users(id) ON DELETE CASCADE,
  phone_e164      text UNIQUE CHECK (phone_e164 IS NULL OR phone_e164 ~ '^\+256[0-9]{9}$'),
  email           citext UNIQUE,
  display_name    text NOT NULL DEFAULT 'Hygienic user' CHECK (char_length(display_name) BETWEEN 1 AND 80),
  role            text NOT NULL DEFAULT 'shopper'
                  CHECK (role IN ('shopper','vendor','specialist','rider','ops_admin','finance_admin','super_admin')),
  status          text NOT NULL DEFAULT 'active' CHECK (status IN ('active','suspended','deleted')),
  date_of_birth   date,
  locale          text NOT NULL DEFAULT 'en-UG' CHECK (locale IN ('en-UG','lg-UG')),
  marketing_opt_in boolean NOT NULL DEFAULT false,
  created_at      timestamptz NOT NULL DEFAULT now(),
  updated_at      timestamptz NOT NULL DEFAULT now(),
  deleted_at      timestamptz
);
CREATE INDEX profiles_role_idx ON app.profiles(role) WHERE status = 'active';
CREATE TRIGGER profiles_touch BEFORE UPDATE ON app.profiles FOR EACH ROW EXECUTE FUNCTION app.touch_updated_at();

-- Create a profile row whenever Supabase Auth creates a user.
CREATE OR REPLACE FUNCTION app.handle_new_auth_user() RETURNS trigger
LANGUAGE plpgsql SECURITY DEFINER SET search_path = app, auth, pg_temp AS $$
BEGIN
  INSERT INTO app.profiles (id, phone_e164, email, display_name)
  VALUES (
    NEW.id,
    CASE WHEN NEW.phone IS NOT NULL AND NEW.phone <> '' THEN '+' || regexp_replace(NEW.phone, '^\+', '') ELSE NULL END,
    NULLIF(NEW.email, ''),
    COALESCE(NEW.raw_user_meta_data->>'display_name', 'Hygienic user')
  )
  ON CONFLICT (id) DO NOTHING;
  RETURN NEW;
END $$;

DROP TRIGGER IF EXISTS on_auth_user_created ON auth.users;
CREATE TRIGGER on_auth_user_created
  AFTER INSERT ON auth.users
  FOR EACH ROW EXECUTE FUNCTION app.handle_new_auth_user();

-- Role is never editable by the user themselves. Enforced by a trigger, independent of RLS.
CREATE OR REPLACE FUNCTION app.protect_profile_role() RETURNS trigger
LANGUAGE plpgsql AS $$
BEGIN
  IF NEW.role IS DISTINCT FROM OLD.role AND NOT (app.is_admin() OR app.is_system()) THEN
    RAISE EXCEPTION 'role changes require an administrator' USING ERRCODE = '42501';
  END IF;
  IF NEW.status IS DISTINCT FROM OLD.status AND NOT (app.is_admin() OR app.is_system()) THEN
    RAISE EXCEPTION 'status changes require an administrator' USING ERRCODE = '42501';
  END IF;
  RETURN NEW;
END $$;
CREATE TRIGGER profiles_protect_role BEFORE UPDATE ON app.profiles FOR EACH ROW EXECUTE FUNCTION app.protect_profile_role();

-- Account deletion: anonymise, keep transactional evidence (orders, ledger, audit remain).
CREATE OR REPLACE FUNCTION app.anonymise_profile(p_user_id uuid) RETURNS void
LANGUAGE plpgsql SECURITY DEFINER SET search_path = app, pg_temp AS $$
BEGIN
  IF NOT (app.is_admin() OR app.is_system() OR app.current_user_id() = p_user_id) THEN
    RAISE EXCEPTION 'not allowed' USING ERRCODE = '42501';
  END IF;
  UPDATE app.profiles
     SET phone_e164 = NULL, email = NULL, display_name = 'Deleted user',
         date_of_birth = NULL, status = 'deleted', deleted_at = now(), marketing_opt_in = false
   WHERE id = p_user_id;
  DELETE FROM app.addresses WHERE user_id = p_user_id;
  DELETE FROM app.carts WHERE user_id = p_user_id;
END $$;
