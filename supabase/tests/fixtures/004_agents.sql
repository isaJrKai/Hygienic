-- Synthetic delegated-agent fixtures. Tokens are non-secret hashes used only by tests.
INSERT INTO app.agents
 (id,owner_user_id,name,client_id,token_hash,scopes,per_order_limit_ugx,daily_limit_ugx,requires_confirmation,expires_at)
VALUES
 ('70000000-0000-0000-0000-00000000000a','00000000-0000-0000-0000-00000000000a','Fixture Agent A','fixture-agent-a',decode('a1a1a1','hex'),ARRAY['catalogue:read','cart:write','quote:read'],0,0,true,now()+interval '30 days'),
 ('70000000-0000-0000-0000-00000000000b','00000000-0000-0000-0000-00000000000b','Fixture Agent B','fixture-agent-b',decode('b2b2b2','hex'),ARRAY['catalogue:read','cart:write','quote:read'],0,0,true,now()+interval '30 days')
ON CONFLICT (id) DO NOTHING;
