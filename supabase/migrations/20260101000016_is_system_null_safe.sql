CREATE OR REPLACE FUNCTION app.is_system() RETURNS boolean
LANGUAGE sql STABLE AS $$
  SELECT COALESCE(NULLIF(current_setting('app.role', true), '') = 'system', false)
$$;

CREATE OR REPLACE FUNCTION app.anonymise_profile(p_user_id uuid) RETURNS void
LANGUAGE plpgsql SECURITY DEFINER SET search_path = app, pg_temp AS $$
DECLARE
  v_previous_role text := current_setting('app.role', true);
BEGIN
  IF NOT (app.is_admin() OR app.is_system() OR app.current_user_id() = p_user_id) THEN
    RAISE EXCEPTION 'not allowed' USING ERRCODE = '42501';
  END IF;

  PERFORM set_config('app.role', 'system', true);
  UPDATE app.profiles
     SET phone_e164 = NULL, email = NULL, display_name = 'Deleted user',
         date_of_birth = NULL, status = 'deleted', deleted_at = now(), marketing_opt_in = false
   WHERE id = p_user_id;
  DELETE FROM app.addresses WHERE user_id = p_user_id;
  DELETE FROM app.carts WHERE user_id = p_user_id;
  PERFORM set_config('app.role', COALESCE(v_previous_role, ''), true);
END $$;

ALTER FUNCTION app.is_system() SET search_path = pg_catalog, app, pg_temp;
ALTER FUNCTION app.anonymise_profile(uuid) SET search_path = pg_catalog, app, pg_temp;