-- Local and staging seed data only. Never run this file in production.
-- Fixed UUIDs make tests deterministic.

INSERT INTO app.hygiene_domains (id, slug, name, icon, blurb, sort_order) VALUES
('10000000-0000-0000-0000-000000000001','oral-dental','Oral & dental','tooth','Clean teeth, fresh breath and confident smiles.',10),
('10000000-0000-0000-0000-000000000002','womens-menstrual','Women''s intimate & menstrual','flower','Period care and intimate wellbeing with dignity.',20),
('10000000-0000-0000-0000-000000000003','mens-grooming','Men''s grooming & intimate','user','Daily grooming, shaving and intimate care.',30),
('10000000-0000-0000-0000-000000000004','sexual-health','Sexual health & wellness','shield','Private, responsible sexual wellbeing products.',40),
('10000000-0000-0000-0000-000000000005','eye-optic','Eye & optic','eye','Lens, eyelid and everyday eye care.',50),
('10000000-0000-0000-0000-000000000006','ear-hearing','Ear & hearing','ear','Safe ear and hearing-device care.',60),
('10000000-0000-0000-0000-000000000007','nose-respiratory','Nose & respiratory','wind','Nasal, mask and breathing-equipment hygiene.',70),
('10000000-0000-0000-0000-000000000008','skin-body','Skin & body','sparkle','Soap, body wash, moisturising and skin care.',80),
('10000000-0000-0000-0000-000000000009','hair-scalp','Hair & scalp','scissors','Hair, scalp, locs and beard care.',90),
('10000000-0000-0000-0000-000000000010','hand-nail','Hand & nail','hand','Handwashing, sanitising and nail care.',100),
('10000000-0000-0000-0000-000000000011','foot','Foot','footprints','Foot freshness, comfort and skin care.',110),
('10000000-0000-0000-0000-000000000012','baby-child','Baby & child','baby','Gentle hygiene for babies and children.',120),
('10000000-0000-0000-0000-000000000013','elderly-incontinence','Elderly & incontinence','heart-hand','Dignified continence and elderly hygiene.',130),
('10000000-0000-0000-0000-000000000014','disability-mobility','Disability & mobility hygiene','accessibility','Accessible personal-care tools and supplies.',140),
('10000000-0000-0000-0000-000000000015','rest-wellbeing','Rest & wellbeing','moon','Practical routines for rest and wellbeing.',150),
('10000000-0000-0000-0000-000000000016','nutrition-wellness','Nutrition & wellness','apple','Non-prescription wellness essentials.',160),
('10000000-0000-0000-0000-000000000017','home-sanitation','Home & surface sanitation','home','Clean homes, surfaces, laundry and water.',170),
('10000000-0000-0000-0000-000000000018','travel-hygiene','Travel & on-the-go','briefcase','Portable hygiene for work, school and travel.',180)
ON CONFLICT (id) DO NOTHING;

INSERT INTO app.categories
(id, domain_id, slug, name, sensitivity, age_scope, allows_products, allows_consultation, restricted, regulatory_flag, sort_order)
VALUES
('20000000-0000-0000-0000-000000000001','10000000-0000-0000-0000-000000000001','toothpaste','Toothpaste','standard','all',true,true,false,'unbs_standard',10),
('20000000-0000-0000-0000-000000000002','10000000-0000-0000-0000-000000000001','toothbrushes','Toothbrushes','standard','all',true,true,false,'none',20),
('20000000-0000-0000-0000-000000000003','10000000-0000-0000-0000-000000000001','denture-care','Denture care','clinical','elderly',true,true,false,'none',30),
('20000000-0000-0000-0000-000000000004','10000000-0000-0000-0000-000000000002','sanitary-pads','Sanitary pads','intimate','all',true,true,false,'unbs_standard',10),
('20000000-0000-0000-0000-000000000005','10000000-0000-0000-0000-000000000002','menstrual-cups','Menstrual cups','intimate','adult_only',true,true,false,'unbs_standard',20),
('20000000-0000-0000-0000-000000000006','10000000-0000-0000-0000-000000000003','mens-body-care','Men''s body care','standard','adult_only',true,true,false,'none',10),
('20000000-0000-0000-0000-000000000007','10000000-0000-0000-0000-000000000004','condoms','Condoms','minor_sensitive','adult_only',true,true,true,'age_gated',10),
('20000000-0000-0000-0000-000000000008','10000000-0000-0000-0000-000000000004','pregnancy-tests','Pregnancy tests','clinical','adult_only',true,true,true,'nda_review',20),
('20000000-0000-0000-0000-000000000009','10000000-0000-0000-0000-000000000005','contact-lens-care','Contact lens care','clinical','adult_only',true,true,true,'nda_review',10),
('20000000-0000-0000-0000-000000000010','10000000-0000-0000-0000-000000000006','hearing-aid-care','Hearing-aid care','standard','all',true,true,false,'none',10),
('20000000-0000-0000-0000-000000000011','10000000-0000-0000-0000-000000000007','saline-nasal-care','Saline nasal care','clinical','all',true,true,true,'nda_review',10),
('20000000-0000-0000-0000-000000000012','10000000-0000-0000-0000-000000000008','soap-body-wash','Soap & body wash','standard','all',true,true,false,'unbs_standard',10),
('20000000-0000-0000-0000-000000000013','10000000-0000-0000-0000-000000000008','deodorant','Deodorant & antiperspirant','standard','all',true,true,false,'unbs_standard',20),
('20000000-0000-0000-0000-000000000014','10000000-0000-0000-0000-000000000009','shampoo-scalp','Shampoo & scalp care','standard','all',true,true,false,'unbs_standard',10),
('20000000-0000-0000-0000-000000000015','10000000-0000-0000-0000-000000000009','wax-hair-removal','Wax & hair removal','standard','adult_only',true,true,false,'none',20),
('20000000-0000-0000-0000-000000000016','10000000-0000-0000-0000-000000000010','handwash-sanitiser','Handwash & sanitiser','standard','all',true,true,false,'unbs_standard',10),
('20000000-0000-0000-0000-000000000017','10000000-0000-0000-0000-000000000011','foot-care','Foot care','standard','all',true,true,false,'none',10),
('20000000-0000-0000-0000-000000000018','10000000-0000-0000-0000-000000000012','baby-diapers','Baby diapers','minor_sensitive','child',true,true,false,'unbs_standard',10),
('20000000-0000-0000-0000-000000000019','10000000-0000-0000-0000-000000000013','adult-incontinence','Adult incontinence','intimate','elderly',true,true,false,'none',10),
('20000000-0000-0000-0000-000000000020','10000000-0000-0000-0000-000000000014','accessible-washing-aids','Accessible washing aids','standard','all',true,true,false,'none',10),
('20000000-0000-0000-0000-000000000021','10000000-0000-0000-0000-000000000015','sleep-hygiene','Sleep hygiene','standard','all',true,true,false,'none',10),
('20000000-0000-0000-0000-000000000022','10000000-0000-0000-0000-000000000016','approved-supplements','Approved supplements','clinical','adult_only',true,true,true,'nda_review',10),
('20000000-0000-0000-0000-000000000023','10000000-0000-0000-0000-000000000017','surface-disinfectant','Surface disinfectant','standard','all',true,true,false,'unbs_standard',10),
('20000000-0000-0000-0000-000000000024','10000000-0000-0000-0000-000000000017','toilet-cleaning','Toilet cleaning','standard','all',true,false,false,'unbs_standard',20),
('20000000-0000-0000-0000-000000000025','10000000-0000-0000-0000-000000000018','travel-kits','Travel hygiene kits','standard','all',true,false,false,'none',10)
ON CONFLICT (id) DO NOTHING;

INSERT INTO app.delivery_zones
(id, slug, name, division, fee_ugx, free_above_ugx, eta_minutes_min, eta_minutes_max, cod_allowed)
VALUES
('30000000-0000-0000-0000-000000000001','kampala-central','Kampala Central','central',5000,100000,45,120,true),
('30000000-0000-0000-0000-000000000002','nakawa','Nakawa','nakawa',6000,120000,60,150,true),
('30000000-0000-0000-0000-000000000003','makindye','Makindye','makindye',6000,120000,60,150,true),
('30000000-0000-0000-0000-000000000004','rubaga','Rubaga','rubaga',7000,150000,75,180,true),
('30000000-0000-0000-0000-000000000005','kawempe','Kawempe','kawempe',7000,150000,75,180,true),
('30000000-0000-0000-0000-000000000006','wakiso-edge','Wakiso edge','wakiso',10000,200000,90,240,false)
ON CONFLICT (id) DO NOTHING;

Seed users, vendors, specialists, orders and payments through a separate test fixture, not the general seed file. Creating rows in auth.users directly is version-sensitive and must use the current Supabase test helpers or Auth Admin API.

5. Database tests

The SQL tests run inside transactions and roll back. They use direct profile fixture rows with deferred constraints only where the local Supabase Auth schema permits it. If the installed Supabase version rejects direct identity fixtures, the agent must create identities with the local Auth Admin endpoint before invoking these files.