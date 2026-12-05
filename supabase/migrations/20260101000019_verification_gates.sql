CREATE OR REPLACE FUNCTION app.protect_vendor_verification() RETURNS trigger
LANGUAGE plpgsql SET search_path = pg_catalog, app, pg_temp AS $$
BEGIN
  IF NOT (app.is_admin() OR app.is_system()) THEN
    IF TG_OP = 'INSERT' THEN
      NEW.status := 'pending_review';
      NEW.reviewed_by := NULL;
      NEW.reviewed_at := NULL;
      NEW.review_note := NULL;
      NEW.commission_bps := 1000;
    ELSIF
      NEW.status IS DISTINCT FROM OLD.status
      OR NEW.reviewed_by IS DISTINCT FROM OLD.reviewed_by
      OR NEW.reviewed_at IS DISTINCT FROM OLD.reviewed_at
      OR NEW.review_note IS DISTINCT FROM OLD.review_note
      OR NEW.commission_bps IS DISTINCT FROM OLD.commission_bps
      OR NEW.payout_phone_e164 IS DISTINCT FROM OLD.payout_phone_e164
      OR NEW.payout_network IS DISTINCT FROM OLD.payout_network
    THEN
      RAISE EXCEPTION 'vendor verification, commission and payout fields are controlled by the platform' USING ERRCODE = '42501';
    END IF;
  END IF;
  RETURN NEW;
END $$;
DROP TRIGGER IF EXISTS vendors_protect_verification ON app.vendors;
CREATE TRIGGER vendors_protect_verification BEFORE INSERT OR UPDATE ON app.vendors
FOR EACH ROW EXECUTE FUNCTION app.protect_vendor_verification();

CREATE OR REPLACE FUNCTION app.protect_specialist_verification() RETURNS trigger
LANGUAGE plpgsql SET search_path = pg_catalog, app, pg_temp AS $$
BEGIN
  IF NOT (app.is_admin() OR app.is_system()) THEN
    IF TG_OP = 'INSERT' THEN
      NEW.status := 'pending_review';
      NEW.verified_by := NULL;
      NEW.verified_at := NULL;
      NEW.review_note := NULL;
      NEW.scope_flag := 'advisor';
      NEW.commission_bps := 1500;
    ELSIF
      NEW.status IS DISTINCT FROM OLD.status
      OR NEW.verified_by IS DISTINCT FROM OLD.verified_by
      OR NEW.verified_at IS DISTINCT FROM OLD.verified_at
      OR NEW.scope_flag IS DISTINCT FROM OLD.scope_flag
      OR NEW.commission_bps IS DISTINCT FROM OLD.commission_bps
      OR NEW.payout_phone_e164 IS DISTINCT FROM OLD.payout_phone_e164
      OR NEW.payout_network IS DISTINCT FROM OLD.payout_network
    THEN
      RAISE EXCEPTION 'verification, scope, commission and payout fields are admin-controlled' USING ERRCODE = '42501';
    END IF;
  END IF;
  RETURN NEW;
END $$;
DROP TRIGGER IF EXISTS specialists_protect ON app.specialists;
CREATE TRIGGER specialists_protect BEFORE INSERT OR UPDATE ON app.specialists
FOR EACH ROW EXECUTE FUNCTION app.protect_specialist_verification();

CREATE OR REPLACE FUNCTION app.enforce_restricted_publish() RETURNS trigger
LANGUAGE plpgsql SET search_path = pg_catalog, app, pg_temp AS $$
DECLARE v_restricted boolean; v_allows boolean; v_vendor_approved boolean;
BEGIN
  SELECT restricted,allows_products INTO v_restricted,v_allows
  FROM app.categories WHERE id=NEW.category_id;
  IF NOT COALESCE(v_allows,false) THEN
    RAISE EXCEPTION 'category does not allow products' USING ERRCODE='23514';
  END IF;
  IF NEW.status='active' AND NOT (app.is_admin() OR app.is_system()) THEN
    SELECT EXISTS(SELECT 1 FROM app.vendors v WHERE v.id=NEW.vendor_id AND v.status='approved' AND v.deleted_at IS NULL)
    INTO v_vendor_approved;
    IF NOT v_vendor_approved THEN
      RAISE EXCEPTION 'products can only be published by approved vendors' USING ERRCODE='42501';
    END IF;
    IF v_restricted THEN
      RAISE EXCEPTION 'restricted category products require admin approval' USING ERRCODE='42501';
    END IF;
  END IF;
  RETURN NEW;
END $$;

DROP POLICY products_read ON app.products;
CREATE POLICY products_read ON app.products FOR SELECT
USING (
 (status='active' AND deleted_at IS NULL AND EXISTS(
   SELECT 1 FROM app.vendors v WHERE v.id=products.vendor_id AND v.status='approved' AND v.deleted_at IS NULL
 ))
 OR vendor_id=app.current_vendor_id() OR app.is_admin() OR app.is_system()
);

DROP POLICY variants_read ON app.product_variants;
CREATE POLICY variants_read ON app.product_variants FOR SELECT
USING (
 (is_active AND EXISTS(
   SELECT 1 FROM app.products p JOIN app.vendors v ON v.id=p.vendor_id
   WHERE p.id=product_variants.product_id AND p.status='active' AND p.deleted_at IS NULL
     AND v.status='approved' AND v.deleted_at IS NULL
 ))
 OR vendor_id=app.current_vendor_id() OR app.is_admin() OR app.is_system()
);

DROP POLICY product_images_read ON app.product_images;
CREATE POLICY product_images_read ON app.product_images FOR SELECT
USING (
 EXISTS(
   SELECT 1 FROM app.products p JOIN app.vendors v ON v.id=p.vendor_id
   WHERE p.id=product_images.product_id AND (
     (p.status='active' AND p.deleted_at IS NULL AND v.status='approved' AND v.deleted_at IS NULL)
     OR p.vendor_id=app.current_vendor_id() OR app.is_admin() OR app.is_system()
   )
 )
);

DROP POLICY consult_services_read ON app.consult_services;
CREATE POLICY consult_services_read ON app.consult_services FOR SELECT
USING (
 (is_active AND EXISTS(
   SELECT 1 FROM app.specialists s
   WHERE s.id=consult_services.specialist_id AND s.status='approved' AND s.deleted_at IS NULL
 ))
 OR specialist_id=app.current_specialist_id() OR app.is_admin() OR app.is_system()
);

DROP POLICY bookings_client_insert ON app.bookings;
CREATE POLICY bookings_client_insert ON app.bookings FOR INSERT
WITH CHECK (
 (client_user_id=app.current_user_id() AND EXISTS(
   SELECT 1 FROM app.specialists s JOIN app.consult_services cs ON cs.specialist_id=s.id
   WHERE s.id=bookings.specialist_id AND s.status='approved' AND s.deleted_at IS NULL
     AND cs.id=bookings.service_id AND cs.is_active
 ))
 OR app.is_system()
);
