-- Synthetic delegated-agent fixtures. Tokens are non-secret hashes used only by tests.
INSERT INTO app.agents
 (id,owner_user_id,name,client_id,token_hash,scopes,per_order_limit_ugx,daily_limit_ugx,requires_confirmation,expires_at)
VALUES
 ('70000000-0000-0000-0000-00000000000a','00000000-0000-0000-0000-00000000000a','Fixture Agent A','fixture-agent-a',digest('hyg_agent_fixture_limited','sha256'),ARRAY['catalogue:read','cart:write','quote:read'],0,0,true,now()+interval '30 days'),
 ('70000000-0000-0000-0000-00000000000b','00000000-0000-0000-0000-00000000000b','Fixture Agent B','fixture-agent-b',digest('hyg_agent_fixture_other','sha256'),ARRAY['catalogue:read','cart:write','quote:read'],0,0,true,now()+interval '30 days')
ON CONFLICT (id) DO NOTHING;

-- A revoked agent token must never authenticate.
INSERT INTO app.agents
 (id,owner_user_id,name,client_id,token_hash,scopes,per_order_limit_ugx,daily_limit_ugx,
  requires_confirmation,allowed_payment_methods,status,expires_at)
VALUES
 ('70000000-0000-0000-0000-00000000000c','00000000-0000-0000-0000-00000000000a',
  'Fixture Revoked Agent','fixture-agent-revoked',
  digest('hyg_agent_fixture_revoked','sha256'),
  ARRAY['catalogue:read','order:create'],10000,20000,true,ARRAY['mtn_momo'],'revoked',now()+interval '30 days')
ON CONFLICT (id) DO NOTHING;

-- Agent A has a distinct delegated cart and an open quote that requires human confirmation.
SELECT set_config('app.user_id','00000000-0000-0000-0000-00000000000a',false);
SELECT set_config('app.agent_id','70000000-0000-0000-0000-00000000000a',false);
SELECT set_config('app.role','shopper',false);
INSERT INTO app.carts(id,user_id,agent_id)
VALUES ('63000000-0000-0000-0000-000000000003',
        '00000000-0000-0000-0000-00000000000a',
        '70000000-0000-0000-0000-00000000000a')
ON CONFLICT (id) DO NOTHING;

INSERT INTO app.quotes
 (id,cart_id,user_id,agent_id,address_id,payment_method,lines,per_vendor,
  grand_total_ugx,status,requires_human_confirmation,expires_at)
VALUES
 ('72000000-0000-0000-0000-00000000000a',
  '63000000-0000-0000-0000-000000000003',
  '00000000-0000-0000-0000-00000000000a',
  '70000000-0000-0000-0000-00000000000a',
  '62000000-0000-0000-0000-000000000001',
  'mtn_momo','[]'::jsonb,'[]'::jsonb,10000,'open',true,now()+interval '1 hour')
ON CONFLICT (id) DO NOTHING;
SELECT set_config('app.user_id','',false);
SELECT set_config('app.agent_id','',false);
SELECT set_config('app.role','',false);

-- Autonomous agent fixture is explicitly configured for bounded, non-human-confirmed checkout.
INSERT INTO app.agents
 (id,owner_user_id,name,client_id,token_hash,scopes,per_order_limit_ugx,daily_limit_ugx,
  requires_confirmation,allowed_payment_methods,status,expires_at)
VALUES
 ('70000000-0000-0000-0000-00000000000d','00000000-0000-0000-0000-00000000000a',
  'Fixture Autonomous Agent','fixture-agent-autonomous',
  digest('hyg_agent_fixture_autonomous','sha256'),
  ARRAY['catalogue:read','cart:write','quote:read','order:create'],10000,15000,false,ARRAY['mtn_momo'],'active',now()+interval '30 days')
ON CONFLICT (id) DO NOTHING;

INSERT INTO app.carts(id,user_id,agent_id)
VALUES ('63000000-0000-0000-0000-000000000004',
        '00000000-0000-0000-0000-00000000000a',
        '70000000-0000-0000-0000-00000000000d')
ON CONFLICT (id) DO NOTHING;

-- Pending destination change is used by the worker-only payout guard regression test.
INSERT INTO app.payout_destination_changes
 (vendor_id,old_phone_e164,new_phone_e164,new_network,requested_by,status)
VALUES
 ('40000000-0000-0000-0000-00000000000a','+256700000000','+256770000001','mtn',
  '00000000-0000-0000-0000-00000000000a','pending');
