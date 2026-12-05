-- Keep agent spend accounting atomic without granting the runtime role direct
-- write access to the protected daily-spend ledger.
CREATE OR REPLACE FUNCTION app.agent_record_spend(
  p_agent_id uuid,
  p_amount_ugx bigint
)
RETURNS void
LANGUAGE plpgsql
SECURITY DEFINER
SET search_path = pg_catalog, app, pg_temp
AS $$
DECLARE
  v_daily_limit bigint;
  v_per_order_limit bigint;
  v_spent bigint;
BEGIN
  IF p_agent_id IS NULL OR p_amount_ugx IS NULL OR p_amount_ugx <= 0 THEN
    RAISE EXCEPTION 'agent spend requires a positive amount and agent'
      USING ERRCODE = '42501';
  END IF;

  IF NOT app.is_system() THEN
    IF p_agent_id IS DISTINCT FROM app.current_agent_id()
       OR NOT EXISTS (
         SELECT 1
           FROM app.agents a
          WHERE a.id = p_agent_id
            AND a.owner_user_id = app.current_user_id()
            AND a.status = 'active'
            AND a.expires_at > now()
       ) THEN
      RAISE EXCEPTION 'agent spend context does not own this active agent'
        USING ERRCODE = '42501';
    END IF;
  END IF;

  SELECT a.daily_limit_ugx, a.per_order_limit_ugx
    INTO v_daily_limit, v_per_order_limit
    FROM app.agents a
   WHERE a.id = p_agent_id
     AND a.status = 'active'
     AND a.expires_at > now()
   FOR UPDATE;

  IF v_daily_limit IS NULL OR v_per_order_limit IS NULL THEN
    RAISE EXCEPTION 'agent is not active' USING ERRCODE = '42501';
  END IF;

  IF p_amount_ugx > v_per_order_limit THEN
    RAISE EXCEPTION 'order exceeds agent per-order limit' USING ERRCODE = '42501';
  END IF;

  INSERT INTO app.agent_daily_spend (agent_id, on_date, spent_ugx)
  VALUES (p_agent_id, (now() AT TIME ZONE 'Africa/Kampala')::date, p_amount_ugx)
  ON CONFLICT (agent_id, on_date)
  DO UPDATE SET spent_ugx = app.agent_daily_spend.spent_ugx + EXCLUDED.spent_ugx
  RETURNING spent_ugx INTO v_spent;

  IF v_spent > v_daily_limit THEN
    RAISE EXCEPTION 'order exceeds agent daily limit' USING ERRCODE = '42501';
  END IF;
END;
$$;

REVOKE ALL ON FUNCTION app.agent_record_spend(uuid, bigint) FROM PUBLIC;
GRANT EXECUTE ON FUNCTION app.agent_record_spend(uuid, bigint)
  TO hygienic_app, hygienic_worker;
