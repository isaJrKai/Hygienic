-- Permit delegated agents to quote only against their owner's cart/address.
-- Human confirmation follows the stored agent policy; autonomous confirmation is a
-- narrowly-scoped transition requiring an active agent explicitly configured for it.
CREATE OR REPLACE FUNCTION app.protect_quote_snapshot()
RETURNS trigger
LANGUAGE plpgsql
SET search_path = pg_catalog, app, pg_temp
AS $$
BEGIN
  IF app.is_admin() OR app.is_system() THEN
    RETURN NEW;
  END IF;

  IF TG_OP = 'INSERT' THEN
    IF NEW.user_id IS DISTINCT FROM app.current_user_id()
       OR NEW.agent_id IS DISTINCT FROM app.current_agent_id()
       OR NEW.requires_human_confirmation IS DISTINCT FROM COALESCE((
         SELECT a.requires_confirmation
           FROM app.agents a
          WHERE a.id = NEW.agent_id
            AND a.owner_user_id = NEW.user_id
            AND a.status = 'active'
            AND a.expires_at > now()
       ), true)
       OR NOT EXISTS (
         SELECT 1
           FROM app.carts c
          WHERE c.id = NEW.cart_id
            AND c.user_id = NEW.user_id
            AND c.agent_id IS NOT DISTINCT FROM NEW.agent_id
       )
       OR NOT EXISTS (
         SELECT 1
           FROM app.addresses a
          WHERE a.id = NEW.address_id
            AND a.user_id = NEW.user_id
       ) THEN
      RAISE EXCEPTION 'quote must belong to the authenticated shopper, delegated cart and shopper address'
        USING ERRCODE = '42501';
    END IF;
    RETURN NEW;
  END IF;

  -- Shopper confirmation: only the status and confirmation timestamp may change.
  IF OLD.status = 'open'
     AND NEW.status = 'confirmed'
     AND OLD.confirmed_by_user_at IS NULL
     AND NEW.confirmed_by_user_at IS NOT NULL
     AND (to_jsonb(NEW) - ARRAY['status', 'confirmed_by_user_at'])
         = (to_jsonb(OLD) - ARRAY['status', 'confirmed_by_user_at']) THEN
    RETURN NEW;
  END IF;

  -- Autonomous agent confirmation: the agent must own the quote and be explicitly
  -- configured for autonomous checkout. No human timestamp is fabricated.
  IF OLD.status = 'open'
     AND NEW.status = 'confirmed'
     AND OLD.agent_id IS NOT NULL
     AND OLD.requires_human_confirmation = false
     AND OLD.confirmed_by_user_at IS NULL
     AND NEW.confirmed_by_user_at IS NULL
     AND app.current_agent_id() = OLD.agent_id
     AND EXISTS (
       SELECT 1
         FROM app.agents a
        WHERE a.id = OLD.agent_id
          AND a.owner_user_id = OLD.user_id
          AND a.requires_confirmation = false
          AND a.status = 'active'
          AND a.expires_at > now()
     )
     AND (to_jsonb(NEW) - ARRAY['status'])
         = (to_jsonb(OLD) - ARRAY['status']) THEN
    RETURN NEW;
  END IF;

  -- Checkout may consume a confirmed quote and attach only its owner's orders.
  IF OLD.status = 'confirmed'
     AND NEW.status = 'consumed'
     AND OLD.consumed_order_ids = ARRAY[]::uuid[]
     AND cardinality(NEW.consumed_order_ids) > 0
     AND (to_jsonb(NEW) - ARRAY['status', 'consumed_order_ids'])
         = (to_jsonb(OLD) - ARRAY['status', 'consumed_order_ids'])
     AND NOT EXISTS (
       SELECT 1
         FROM unnest(NEW.consumed_order_ids) AS consumed(order_id)
        WHERE NOT EXISTS (
          SELECT 1
            FROM app.orders o
           WHERE o.id = consumed.order_id
             AND o.user_id = NEW.user_id
        )
     ) THEN
    RETURN NEW;
  END IF;

  RAISE EXCEPTION 'quote snapshot is immutable; only confirmation and checkout consumption are allowed'
    USING ERRCODE = '42501';
END;
$$;
