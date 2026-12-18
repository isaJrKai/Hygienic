-- Synthetic consultation fixtures. All message bodies are deterministic ciphertext bytes.
-- Clinical fixtures must model the same review contract as production: attributable
-- registration evidence plus at least one reviewer-approved consultation category.
SELECT set_config('app.role','system',false);

INSERT INTO app.specialists(
  id,user_id,slug,display_name,specialist_type,scope_flag,status,
  register_name,register_number
)
VALUES
 (
  '50000000-0000-0000-0000-00000000000a',
  '00000000-0000-0000-0000-00000000000c',
  'specialist-a','Fixture Specialist A','dentist','clinical','pending_review',
  'Synthetic clinical register','FIXTURE-DENTIST-A'
 ),
 (
  '50000000-0000-0000-0000-00000000000b',
  '00000000-0000-0000-0000-00000000000d',
  'specialist-b','Fixture Specialist B','dentist','clinical','pending_review',
  'Synthetic clinical register','FIXTURE-DENTIST-B'
 )
ON CONFLICT (id) DO NOTHING;

-- Assign a deterministic active consultation-enabled category. These mappings
-- exist only in the disposable test database and are explicitly reviewer-owned.
INSERT INTO app.specialist_categories (specialist_id,category_id,approved_by)
SELECT s.id,c.id,'00000000-0000-0000-0000-00000000000a'
FROM app.specialists s
CROSS JOIN LATERAL (
  SELECT id
  FROM app.categories
  WHERE is_active AND allows_consultation
  ORDER BY sort_order,id
  LIMIT 1
) c
WHERE s.id IN (
  '50000000-0000-0000-0000-00000000000a',
  '50000000-0000-0000-0000-00000000000b'
)
ON CONFLICT DO NOTHING;

-- Approve only after the evidence and reviewer-assigned category are present.
UPDATE app.specialists
SET status='approved',
    verified_by='00000000-0000-0000-0000-00000000000a',
    verified_at=now()
WHERE id IN (
  '50000000-0000-0000-0000-00000000000a',
  '50000000-0000-0000-0000-00000000000b'
);
RESET app.role;

INSERT INTO app.consult_services(id,specialist_id,title,mode,duration_min,price_ugx,is_free)
VALUES
 ('51000000-0000-0000-0000-00000000000a','50000000-0000-0000-0000-00000000000a','Test consultation A','chat',30,50000,false),
 ('51000000-0000-0000-0000-00000000000b','50000000-0000-0000-0000-00000000000b','Test consultation B','chat',30,50000,false)
ON CONFLICT (id) DO NOTHING;

INSERT INTO app.bookings
 (id,booking_number,client_user_id,specialist_id,service_id,mode,status,scheduled_start,scheduled_end,
  price_ugx,commission_ugx,specialist_net_ugx,payment_method,age_confirmed)
VALUES
 ('52000000-0000-0000-0000-00000000000a','CON-ABC234','00000000-0000-0000-0000-00000000000e','50000000-0000-0000-0000-00000000000a','51000000-0000-0000-0000-00000000000a','chat','confirmed','2027-01-10 10:00:00+03','2027-01-10 10:30:00+03',50000,7500,42500,'mtn_momo',true),
 ('52000000-0000-0000-0000-00000000000b','CON-DEF567','00000000-0000-0000-0000-00000000000f','50000000-0000-0000-0000-00000000000b','51000000-0000-0000-0000-00000000000b','chat','completed','2027-01-10 11:00:00+03','2027-01-10 11:30:00+03',50000,7500,42500,'mtn_momo',true),
 ('52000000-0000-0000-0000-00000000000c','CON-GHJ789','00000000-0000-0000-0000-00000000000e','50000000-0000-0000-0000-00000000000a','51000000-0000-0000-0000-00000000000a','chat','confirmed','2027-01-12 10:00:00+03','2027-01-12 10:30:00+03',50000,7500,42500,'mtn_momo',true)
ON CONFLICT (id) DO NOTHING;

INSERT INTO app.consult_messages(id,booking_id,sender_user_id,sender_role,body_cipher,cipher_key_version)
VALUES
 ('53000000-0000-0000-0000-00000000000a','52000000-0000-0000-0000-00000000000a','00000000-0000-0000-0000-00000000000c','specialist',decode('aabbccdd','hex'),1),
 ('53000000-0000-0000-0000-00000000000b','52000000-0000-0000-0000-00000000000b','00000000-0000-0000-0000-00000000000d','specialist',decode('11223344','hex'),1)
ON CONFLICT (id) DO NOTHING;
