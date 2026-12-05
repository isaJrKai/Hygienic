BEGIN;

SELECT set_config('app.user_id','00000000-0000-0000-0000-00000000000a',true);
SELECT set_config('app.agent_id','70000000-0000-0000-0000-00000000000a',true);
SELECT set_config('app.role','shopper',true);

DO $$
BEGIN
  IF EXISTS (
    SELECT 1 FROM app.agents
    WHERE owner_user_id = '00000000-0000-0000-0000-00000000000b'
  ) THEN
    RAISE EXCEPTION 'agent can read another user''s agents';
  END IF;

  IF EXISTS (
    SELECT 1 FROM app.quotes
    WHERE user_id = '00000000-0000-0000-0000-00000000000b'
  ) THEN
    RAISE EXCEPTION 'agent can read another user''s quotes';
  END IF;
END $$;

DO $$
BEGIN
  BEGIN
    INSERT INTO app.agents
      (owner_user_id, name, client_id, token_hash, scopes,
       per_order_limit_ugx, daily_limit_ugx, requires_confirmation, expires_at)
    VALUES
      ('00000000-0000-0000-0000-00000000000a',
       'Unsafe Agent',
       'unsafe-test',
       extensions.digest('test-token','sha256'),
       ARRAY['order:create'],
       0,
       0,
       false,
       now() + interval '1 day');
    RAISE EXCEPTION 'unsafe autonomous agent configuration was accepted';
  EXCEPTION WHEN check_violation THEN
    NULL;
  END;
END $$;

ROLLBACK;