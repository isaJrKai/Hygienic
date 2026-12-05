-- Synthetic identities for local database tests only. Never run in production.
-- auth.users is the identity source; the profile trigger creates app.profiles rows.
INSERT INTO auth.users
  (id, aud, role, email, encrypted_password, email_confirmed_at,
   raw_app_meta_data, raw_user_meta_data, created_at, updated_at)
VALUES
  ('00000000-0000-0000-0000-00000000000a','authenticated','authenticated','shopper-a@hygienic.test','',now(),'{}','{"display_name":"Shopper A"}',now(),now()),
  ('00000000-0000-0000-0000-00000000000b','authenticated','authenticated','shopper-b@hygienic.test','',now(),'{}','{"display_name":"Shopper B"}',now(),now()),
  ('00000000-0000-0000-0000-00000000000c','authenticated','authenticated','specialist-a@hygienic.test','',now(),'{}','{"display_name":"Specialist A"}',now(),now()),
  ('00000000-0000-0000-0000-00000000000d','authenticated','authenticated','specialist-b@hygienic.test','',now(),'{}','{"display_name":"Specialist B"}',now(),now()),
  ('00000000-0000-0000-0000-00000000000e','authenticated','authenticated','client-a@hygienic.test','',now(),'{}','{"display_name":"Consultation Client A"}',now(),now()),
  ('00000000-0000-0000-0000-00000000000f','authenticated','authenticated','client-b@hygienic.test','',now(),'{}','{"display_name":"Consultation Client B"}',now(),now())
ON CONFLICT (id) DO NOTHING;

SELECT set_config('app.role','system',false);
UPDATE app.profiles
   SET role='specialist'
 WHERE id IN ('00000000-0000-0000-0000-00000000000c','00000000-0000-0000-0000-00000000000d');
RESET app.role;
