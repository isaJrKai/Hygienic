BEGIN;

SELECT set_config('app.user_id','00000000-0000-0000-0000-00000000000a',true);
SELECT set_config('app.role','shopper',true);

DO $$
DECLARE
  v_vendor uuid;
  v_specialist uuid;
  v_service uuid;
BEGIN
  INSERT INTO app.vendors
    (slug,name,owner_user_id,status,division,pickup_address,commission_bps,reviewed_by,reviewed_at)
  VALUES
    ('verification-guard-vendor','Verification Guard Vendor',
     '00000000-0000-0000-0000-00000000000a','approved','central','Kampala test pickup',
     0,'00000000-0000-0000-0000-00000000000a',now())
  RETURNING id INTO v_vendor;

  IF NOT EXISTS (
    SELECT 1 FROM app.vendors
    WHERE id=v_vendor AND status='pending_review'
      AND reviewed_by IS NULL AND reviewed_at IS NULL AND commission_bps=1000
  ) THEN
    RAISE EXCEPTION 'vendor insert bypassed platform verification defaults';
  END IF;

  PERFORM set_config('app.vendor_id',v_vendor::text,true);
  BEGIN
    UPDATE app.vendors SET status='approved' WHERE id=v_vendor;
    RAISE EXCEPTION 'vendor owner changed verification status';
  EXCEPTION WHEN insufficient_privilege THEN
    NULL;
  END;

  INSERT INTO app.specialists
    (user_id,slug,display_name,specialist_type,scope_flag,status,
     verified_by,verified_at,commission_bps)
  VALUES
    ('00000000-0000-0000-0000-00000000000a','verification-guard-specialist',
     'Verification Guard Specialist','dentist','clinical','approved',
     '00000000-0000-0000-0000-00000000000a',now(),0)
  RETURNING id INTO v_specialist;

  IF NOT EXISTS (
    SELECT 1 FROM app.specialists
    WHERE id=v_specialist AND status='pending_review'
      AND verified_by IS NULL AND verified_at IS NULL
      AND scope_flag='clinical' AND commission_bps=1500
  ) THEN
    RAISE EXCEPTION 'specialist insert bypassed platform verification defaults';
  END IF;

  PERFORM set_config('app.specialist_id',v_specialist::text,true);
  BEGIN
    UPDATE app.specialists SET status='approved' WHERE id=v_specialist;
    RAISE EXCEPTION 'specialist owner changed verification status';
  EXCEPTION WHEN insufficient_privilege THEN
    NULL;
  END;

  PERFORM set_config('app.vendor_id',v_vendor::text,true);
  BEGIN
    INSERT INTO app.products(vendor_id,category_id,slug,name,status)
    VALUES (v_vendor,'20000000-0000-0000-0000-000000000001',
            'verification-guard-product','Verification Guard Product','active');
    RAISE EXCEPTION 'unapproved vendor published a product';
  EXCEPTION WHEN insufficient_privilege THEN
    NULL;
  END;

  PERFORM set_config('app.specialist_id',v_specialist::text,true);
  INSERT INTO app.consult_services
    (specialist_id,title,mode,duration_min,price_ugx,is_free,is_active)
  VALUES (v_specialist,'Pending specialist service','chat',30,50000,false,true)
  RETURNING id INTO v_service;

  PERFORM set_config('app.user_id','00000000-0000-0000-0000-00000000000b',true);
  PERFORM set_config('app.vendor_id','',true);
  PERFORM set_config('app.specialist_id','',true);
  IF EXISTS (SELECT 1 FROM app.consult_services WHERE id=v_service) THEN
    RAISE EXCEPTION 'pending specialist service was publicly visible';
  END IF;

  BEGIN
    INSERT INTO app.bookings
      (booking_number,client_user_id,specialist_id,service_id,mode,status,
       scheduled_start,scheduled_end,price_ugx,commission_ugx,specialist_net_ugx,
       payment_method,age_confirmed)
    VALUES
      ('CON-GHJ789','00000000-0000-0000-0000-00000000000b',v_specialist,v_service,
       'chat','confirmed',now()+interval '5 days',now()+interval '5 days 30 minutes',
       50000,7500,42500,'mtn_momo',true);
    RAISE EXCEPTION 'client booked an unapproved specialist';
  EXCEPTION WHEN insufficient_privilege THEN
    NULL;
  END;
END $$;

ROLLBACK;
