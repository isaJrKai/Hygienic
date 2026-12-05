-- One shopper account may hold one cart per delegated agent.
-- The predicate exactly matches the agent-cart ON CONFLICT target.
CREATE UNIQUE INDEX IF NOT EXISTS carts_agent_unique
  ON app.carts (user_id, agent_id)
  WHERE user_id IS NOT NULL AND agent_id IS NOT NULL;
