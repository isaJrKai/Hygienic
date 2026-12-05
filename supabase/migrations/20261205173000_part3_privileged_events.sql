-- Part 3 privileged writes. Keep audit, payments and outbox immutable to the
-- runtime role; expose only domain-specific SECURITY DEFINER operations.
-- Every function verifies the actor and entity relationship before writing.

CREATE OR REPLACE FUNCTION app.record_vendor_created(p_vendor_id uuid)
RETURNS void LANGUAGE plpgsql SECURITY DEFINER
SET search_path = pg_catalog, app, pg_temp AS $$
DECLARE v_slug text;
BEGIN
  IF app.current_user_id() IS NULL THEN RAISE EXCEPTION 'authenticated vendor owner is required' USING ERRCODE = '42501'; END IF;
  SELECT v.slug::text INTO v_slug FROM app.vendors v
   WHERE v.id = p_vendor_id AND v.owner_user_id = app.current_user_id()
     AND EXISTS (SELECT 1 FROM app.vendor_members vm WHERE vm.vendor_id = v.id AND vm.user_id = app.current_user_id() AND vm.member_role = 'owner');
  IF NOT FOUND THEN RAISE EXCEPTION 'vendor registration is not owned by the actor' USING ERRCODE = '42501'; END IF;
  INSERT INTO app.audit_log (actor_user_id,actor_role,vendor_id,action,entity_type,entity_id,after,request_id)
  VALUES (app.current_user_id(),app.current_role_name(),p_vendor_id,'vendor.created','vendor',p_vendor_id,
          jsonb_build_object('slug',v_slug),NULLIF(current_setting('app.request_id',true),''));
  INSERT INTO app.outbox (topic,aggregate_id,payload)
  VALUES ('vendor.registered',p_vendor_id,jsonb_build_object('vendor_id',p_vendor_id));
END $$;

CREATE OR REPLACE FUNCTION app.enqueue_vendor_payout_destination_change(p_change_id bigint)
RETURNS void LANGUAGE plpgsql SECURITY DEFINER
SET search_path = pg_catalog, app, pg_temp AS $$
DECLARE v_vendor_id uuid;
BEGIN
  SELECT c.vendor_id INTO v_vendor_id FROM app.payout_destination_changes c
   WHERE c.id=p_change_id AND c.status='pending' AND c.requested_by=app.current_user_id()
     AND c.vendor_id=app.current_vendor_id()
     AND EXISTS (SELECT 1 FROM app.vendor_members vm WHERE vm.vendor_id=c.vendor_id AND vm.user_id=app.current_user_id());
  IF NOT FOUND THEN RAISE EXCEPTION 'payout destination request is not owned by this vendor actor' USING ERRCODE = '42501'; END IF;
  INSERT INTO app.outbox (topic,aggregate_id,payload)
  VALUES ('payout.destination_change_requested',v_vendor_id,jsonb_build_object('vendor_id',v_vendor_id,'change_id',p_change_id));
END $$;

CREATE OR REPLACE FUNCTION app.record_vendor_order_status(p_order_id uuid,p_vendor_id uuid,p_before text,p_after text)
RETURNS void LANGUAGE plpgsql SECURITY DEFINER
SET search_path = pg_catalog, app, pg_temp AS $$
DECLARE v_status text;
BEGIN
  IF p_before IS NULL OR p_after IS NULL OR p_before=p_after OR p_vendor_id IS DISTINCT FROM app.current_vendor_id()
     OR NOT EXISTS (SELECT 1 FROM app.vendor_members vm WHERE vm.vendor_id=p_vendor_id AND vm.user_id=app.current_user_id()) THEN
    RAISE EXCEPTION 'invalid vendor order event context' USING ERRCODE = '42501';
  END IF;
  SELECT o.status::text INTO v_status FROM app.orders o WHERE o.id=p_order_id AND o.vendor_id=p_vendor_id;
  IF NOT FOUND OR v_status IS DISTINCT FROM p_after THEN RAISE EXCEPTION 'order status event does not match the stored order' USING ERRCODE = '42501'; END IF;
  INSERT INTO app.audit_log (actor_user_id,actor_role,vendor_id,action,entity_type,entity_id,before,after,request_id)
  VALUES (app.current_user_id(),app.current_role_name(),p_vendor_id,'order.status_changed','order',p_order_id,
          jsonb_build_object('status',p_before),jsonb_build_object('status',p_after),NULLIF(current_setting('app.request_id',true),''));
  INSERT INTO app.outbox (topic,aggregate_id,payload)
  VALUES ('order.status_changed',p_order_id,jsonb_build_object('order_id',p_order_id,'status',p_after));
END $$;

CREATE OR REPLACE FUNCTION app.record_specialist_application(p_specialist_id uuid)
RETURNS void LANGUAGE plpgsql SECURITY DEFINER
SET search_path = pg_catalog, app, pg_temp AS $$
DECLARE v_type text;
BEGIN
  SELECT s.specialist_type::text INTO v_type FROM app.specialists s WHERE s.id=p_specialist_id AND s.user_id=app.current_user_id();
  IF NOT FOUND THEN RAISE EXCEPTION 'specialist application is not owned by the actor' USING ERRCODE = '42501'; END IF;
  INSERT INTO app.audit_log (actor_user_id,actor_role,specialist_id,action,entity_type,entity_id,after,request_id)
  VALUES (app.current_user_id(),app.current_role_name(),p_specialist_id,'specialist.applied','specialist',p_specialist_id,
          jsonb_build_object('specialist_type',v_type),NULLIF(current_setting('app.request_id',true),''));
  INSERT INTO app.outbox (topic,aggregate_id,payload)
  VALUES ('specialist.applied',p_specialist_id,jsonb_build_object('specialist_id',p_specialist_id));
END $$;

CREATE OR REPLACE FUNCTION app.record_specialist_completion(p_booking_id uuid,p_specialist_id uuid,p_escalated boolean)
RETURNS void LANGUAGE plpgsql SECURITY DEFINER
SET search_path = pg_catalog, app, pg_temp AS $$
DECLARE v_user_id uuid; v_escalated boolean;
BEGIN
  SELECT s.user_id,co.escalated INTO v_user_id,v_escalated
    FROM app.bookings b JOIN app.specialists s ON s.id=b.specialist_id
    JOIN app.consult_outcomes co ON co.booking_id=b.id
   WHERE b.id=p_booking_id AND b.specialist_id=p_specialist_id AND b.status='completed';
  IF NOT FOUND OR v_user_id IS DISTINCT FROM app.current_user_id()
     OR p_specialist_id IS DISTINCT FROM app.current_specialist_id()
     OR v_escalated IS DISTINCT FROM p_escalated THEN
    RAISE EXCEPTION 'consultation completion event is not owned by this specialist' USING ERRCODE = '42501';
  END IF;
  INSERT INTO app.audit_log (actor_user_id,actor_role,specialist_id,action,entity_type,entity_id,after,request_id)
  VALUES (app.current_user_id(),app.current_role_name(),p_specialist_id,'consult.completed','booking',p_booking_id,
          jsonb_build_object('escalated',p_escalated),NULLIF(current_setting('app.request_id',true),''));
  INSERT INTO app.outbox (topic,aggregate_id,payload)
  VALUES ('consult.completed',p_booking_id,jsonb_build_object('booking_id',p_booking_id,'specialist_id',p_specialist_id));
END $$;

CREATE OR REPLACE FUNCTION app.record_consult_booking(p_booking_id uuid,p_provider text,p_our_ref text,p_payer_phone_e164 text)
RETURNS uuid LANGUAGE plpgsql SECURITY DEFINER
SET search_path = pg_catalog, app, pg_temp AS $$
DECLARE v_price bigint; v_method text; v_status text; v_specialist_id uuid; v_payment_id uuid := NULL;
BEGIN
  SELECT b.price_ugx,b.payment_method,b.status::text,b.specialist_id
    INTO v_price,v_method,v_status,v_specialist_id
    FROM app.bookings b WHERE b.id=p_booking_id AND b.client_user_id=app.current_user_id() FOR UPDATE;
  IF NOT FOUND THEN RAISE EXCEPTION 'booking is not owned by the authenticated client' USING ERRCODE = '42501'; END IF;
  IF v_method='free' THEN
    IF v_price<>0 OR v_status<>'confirmed' OR p_provider IS NOT NULL OR p_our_ref IS NOT NULL OR p_payer_phone_e164 IS NOT NULL THEN
      RAISE EXCEPTION 'free consultation payment state is invalid' USING ERRCODE = '42501';
    END IF;
  ELSE
    IF v_price<=0 OR v_status<>'pending_payment' OR p_provider IS DISTINCT FROM v_method
       OR p_provider NOT IN ('mtn_momo','airtel_money') OR p_our_ref !~ '^PAY-[A-HJ-NP-Z2-9]{12}$'
       OR p_payer_phone_e164 !~ '^\+256[0-9]{9}$' THEN
      RAISE EXCEPTION 'consultation payment initiation does not match the booking' USING ERRCODE = '42501';
    END IF;
    v_payment_id := gen_random_uuid();
    INSERT INTO app.payments (id,booking_id,provider,our_ref,payer_phone_e164,amount_ugx,status)
    VALUES (v_payment_id,p_booking_id,p_provider,p_our_ref,p_payer_phone_e164,v_price,'initiated');
    INSERT INTO app.outbox (topic,aggregate_id,payload)
    VALUES ('payment.initiate',v_payment_id,jsonb_build_object('payment_id',v_payment_id,'booking_id',p_booking_id,'provider',p_provider));
  END IF;
  INSERT INTO app.audit_log (actor_user_id,actor_role,specialist_id,action,entity_type,entity_id,after,request_id)
  VALUES (app.current_user_id(),app.current_role_name(),v_specialist_id,'booking.created','booking',p_booking_id,
          jsonb_build_object('status',v_status,'price_ugx',v_price),NULLIF(current_setting('app.request_id',true),''));
  RETURN v_payment_id;
END $$;

CREATE OR REPLACE FUNCTION app.record_consult_message_created(p_booking_id uuid,p_message_id uuid)
RETURNS void LANGUAGE plpgsql SECURITY DEFINER
SET search_path = pg_catalog, app, pg_temp AS $$
DECLARE v_sender uuid; v_sender_role text; v_client uuid; v_specialist uuid;
BEGIN
  SELECT m.sender_user_id,m.sender_role,b.client_user_id,b.specialist_id
    INTO v_sender,v_sender_role,v_client,v_specialist
    FROM app.consult_messages m JOIN app.bookings b ON b.id=m.booking_id
   WHERE m.id=p_message_id AND m.booking_id=p_booking_id;
  IF NOT FOUND OR v_sender IS DISTINCT FROM app.current_user_id()
     OR NOT ((v_sender_role='client' AND v_client=app.current_user_id())
       OR (v_sender_role='specialist' AND EXISTS (SELECT 1 FROM app.specialists s WHERE s.id=v_specialist AND s.user_id=app.current_user_id()))) THEN
    RAISE EXCEPTION 'consultation message event is not owned by the sender' USING ERRCODE = '42501';
  END IF;
  INSERT INTO app.outbox (topic,aggregate_id,payload)
  VALUES ('consult.message_created',p_booking_id,jsonb_build_object('booking_id',p_booking_id,'message_id',p_message_id));
END $$;

CREATE OR REPLACE FUNCTION app.record_booking_status_changed(p_booking_id uuid,p_before text,p_after text)
RETURNS void LANGUAGE plpgsql SECURITY DEFINER
SET search_path = pg_catalog, app, pg_temp AS $$
DECLARE v_status text; v_client uuid; v_specialist uuid;
BEGIN
  SELECT b.status::text,b.client_user_id,b.specialist_id INTO v_status,v_client,v_specialist
    FROM app.bookings b WHERE b.id=p_booking_id;
  IF NOT FOUND OR p_before IS NULL OR p_after IS NULL OR p_before=p_after OR v_status IS DISTINCT FROM p_after
     OR NOT (v_client=app.current_user_id() OR EXISTS (SELECT 1 FROM app.specialists s WHERE s.id=v_specialist AND s.user_id=app.current_user_id())) THEN
    RAISE EXCEPTION 'booking status event is not owned by a participant' USING ERRCODE = '42501';
  END IF;
  INSERT INTO app.audit_log (actor_user_id,actor_role,specialist_id,action,entity_type,entity_id,before,after,request_id)
  VALUES (app.current_user_id(),app.current_role_name(),v_specialist,'booking.status_changed','booking',p_booking_id,
          jsonb_build_object('status',p_before),jsonb_build_object('status',p_after),NULLIF(current_setting('app.request_id',true),''));
END $$;

CREATE OR REPLACE FUNCTION app.record_admin_decision(p_action text,p_entity_type text,p_entity_id uuid,p_reason text,p_before text,p_after text)
RETURNS void LANGUAGE plpgsql SECURITY DEFINER
SET search_path = pg_catalog, app, pg_temp AS $$
BEGIN
  IF NOT app.is_admin() OR NOT (
    (p_action='vendor.moderated' AND p_entity_type='vendor')
    OR (p_action='specialist.moderated' AND p_entity_type='specialist')
    OR (p_action='product.moderated' AND p_entity_type='product')
  ) THEN RAISE EXCEPTION 'administrator audit action is not permitted' USING ERRCODE = '42501'; END IF;
  INSERT INTO app.audit_log (actor_user_id,actor_role,action,entity_type,entity_id,reason,before,after,request_id)
  VALUES (app.current_user_id(),app.current_role_name(),p_action,p_entity_type,p_entity_id,p_reason,
          jsonb_build_object('status',p_before),jsonb_build_object('status',p_after),NULLIF(current_setting('app.request_id',true),''));
END $$;

CREATE OR REPLACE FUNCTION app.enqueue_product_moderated(p_product_id uuid,p_vendor_id uuid,p_status text)
RETURNS void LANGUAGE plpgsql SECURITY DEFINER
SET search_path = pg_catalog, app, pg_temp AS $$
DECLARE v_vendor_id uuid; v_status text;
BEGIN
  IF NOT app.is_admin() THEN RAISE EXCEPTION 'administrator access required' USING ERRCODE = '42501'; END IF;
  SELECT p.vendor_id,p.status::text INTO v_vendor_id,v_status FROM app.products p WHERE p.id=p_product_id;
  IF NOT FOUND OR v_vendor_id IS DISTINCT FROM p_vendor_id OR v_status IS DISTINCT FROM p_status THEN
    RAISE EXCEPTION 'product moderation event does not match the stored product' USING ERRCODE = '42501';
  END IF;
  INSERT INTO app.outbox (topic,aggregate_id,payload)
  VALUES ('product.moderated',p_product_id,jsonb_build_object('product_id',p_product_id,'vendor_id',p_vendor_id,'status',p_status));
END $$;

CREATE OR REPLACE FUNCTION app.record_payout_destination_decision(p_change_id bigint,p_status text)
RETURNS void LANGUAGE plpgsql SECURITY DEFINER
SET search_path = pg_catalog, app, pg_temp AS $$
DECLARE v_vendor_id uuid; v_specialist_id uuid; v_status text; v_aggregate_id uuid;
BEGIN
  IF NOT app.is_admin() THEN RAISE EXCEPTION 'administrator access required' USING ERRCODE = '42501'; END IF;
  SELECT c.vendor_id,c.specialist_id,c.status INTO v_vendor_id,v_specialist_id,v_status
    FROM app.payout_destination_changes c WHERE c.id=p_change_id AND c.approved_by=app.current_user_id();
  IF NOT FOUND OR v_status IS DISTINCT FROM p_status OR p_status NOT IN ('approved','rejected') THEN
    RAISE EXCEPTION 'payout destination decision does not match the approved change' USING ERRCODE = '42501';
  END IF;
  v_aggregate_id := COALESCE(v_vendor_id,v_specialist_id);
  INSERT INTO app.audit_log (actor_user_id,actor_role,action,entity_type,reason,before,after,request_id)
  VALUES (app.current_user_id(),app.current_role_name(),'payout.destination_change_decided','payout_destination_change',NULL,
          jsonb_build_object('change_id',p_change_id,'status','pending'),
          jsonb_build_object('change_id',p_change_id,'status',p_status),NULLIF(current_setting('app.request_id',true),''));
  INSERT INTO app.outbox (topic,aggregate_id,payload)
  VALUES ('payout.destination_change_decided',v_aggregate_id,
          jsonb_build_object('change_id',p_change_id,'status',p_status,'vendor_id',v_vendor_id,'specialist_id',v_specialist_id));
END $$;

REVOKE ALL ON FUNCTION app.record_vendor_created(uuid) FROM PUBLIC,anon,authenticated,service_role,hygienic_worker;
REVOKE ALL ON FUNCTION app.enqueue_vendor_payout_destination_change(bigint) FROM PUBLIC,anon,authenticated,service_role,hygienic_worker;
REVOKE ALL ON FUNCTION app.record_vendor_order_status(uuid,uuid,text,text) FROM PUBLIC,anon,authenticated,service_role,hygienic_worker;
REVOKE ALL ON FUNCTION app.record_specialist_application(uuid) FROM PUBLIC,anon,authenticated,service_role,hygienic_worker;
REVOKE ALL ON FUNCTION app.record_specialist_completion(uuid,uuid,boolean) FROM PUBLIC,anon,authenticated,service_role,hygienic_worker;
REVOKE ALL ON FUNCTION app.record_consult_booking(uuid,text,text,text) FROM PUBLIC,anon,authenticated,service_role,hygienic_worker;
REVOKE ALL ON FUNCTION app.record_consult_message_created(uuid,uuid) FROM PUBLIC,anon,authenticated,service_role,hygienic_worker;
REVOKE ALL ON FUNCTION app.record_booking_status_changed(uuid,text,text) FROM PUBLIC,anon,authenticated,service_role,hygienic_worker;
REVOKE ALL ON FUNCTION app.record_admin_decision(text,text,uuid,text,text,text) FROM PUBLIC,anon,authenticated,service_role,hygienic_worker;
REVOKE ALL ON FUNCTION app.enqueue_product_moderated(uuid,uuid,text) FROM PUBLIC,anon,authenticated,service_role,hygienic_worker;
REVOKE ALL ON FUNCTION app.record_payout_destination_decision(bigint,text) FROM PUBLIC,anon,authenticated,service_role,hygienic_worker;

GRANT EXECUTE ON FUNCTION
  app.record_vendor_created(uuid),
  app.enqueue_vendor_payout_destination_change(bigint),
  app.record_vendor_order_status(uuid,uuid,text,text),
  app.record_specialist_application(uuid),
  app.record_specialist_completion(uuid,uuid,boolean),
  app.record_consult_booking(uuid,text,text,text),
  app.record_consult_message_created(uuid,uuid),
  app.record_booking_status_changed(uuid,text,text),
  app.record_admin_decision(text,text,uuid,text,text,text),
  app.enqueue_product_moderated(uuid,uuid,text),
  app.record_payout_destination_decision(bigint,text)
TO hygienic_app;
