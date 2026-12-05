-- Bucket creation is repeatable.
INSERT INTO storage.buckets (id, name, public, file_size_limit, allowed_mime_types)
VALUES
  (
    'product-media',
    'product-media',
    true,
    2097152,
    ARRAY['image/jpeg','image/png','image/webp']
  ),
  (
    'vendor-docs',
    'vendor-docs',
    false,
    5242880,
    ARRAY['application/pdf','image/jpeg','image/png']
  ),
  (
    'consult-attachments',
    'consult-attachments',
    false,
    5242880,
    ARRAY['application/pdf','image/jpeg','image/png','image/webp']
  )
ON CONFLICT (id) DO UPDATE SET
  public = EXCLUDED.public,
  file_size_limit = EXCLUDED.file_size_limit,
  allowed_mime_types = EXCLUDED.allowed_mime_types;

-- Public product images. Upload path:
-- vendors/{vendor_id}/products/{product_id}/{uuid}.webp
CREATE POLICY product_media_public_read
ON storage.objects FOR SELECT
USING (bucket_id = 'product-media');

CREATE POLICY product_media_vendor_insert
ON storage.objects FOR INSERT
TO authenticated
WITH CHECK (
  bucket_id = 'product-media'
  AND (storage.foldername(name))[1] = 'vendors'
  AND (storage.foldername(name))[2] = app.current_vendor_id()::text
  AND (storage.foldername(name))[3] = 'products'
);

CREATE POLICY product_media_vendor_update
ON storage.objects FOR UPDATE
TO authenticated
USING (
  bucket_id = 'product-media'
  AND (storage.foldername(name))[1] = 'vendors'
  AND (
    (storage.foldername(name))[2] = app.current_vendor_id()::text
    OR app.is_admin()
  )
)
WITH CHECK (
  bucket_id = 'product-media'
  AND (storage.foldername(name))[1] = 'vendors'
  AND (
    (storage.foldername(name))[2] = app.current_vendor_id()::text
    OR app.is_admin()
  )
);

CREATE POLICY product_media_vendor_delete
ON storage.objects FOR DELETE
TO authenticated
USING (
  bucket_id = 'product-media'
  AND (
    (storage.foldername(name))[2] = app.current_vendor_id()::text
    OR app.is_admin()
  )
);

-- Vendor documents. Only the vendor owner/team and admins may write.
-- Only admins may read verification evidence after upload.
CREATE POLICY vendor_docs_insert
ON storage.objects FOR INSERT
TO authenticated
WITH CHECK (
  bucket_id = 'vendor-docs'
  AND (storage.foldername(name))[1] = 'vendors'
  AND (
    (storage.foldername(name))[2] = app.current_vendor_id()::text
    OR app.is_admin()
  )
);

CREATE POLICY vendor_docs_admin_read
ON storage.objects FOR SELECT
TO authenticated
USING (
  bucket_id = 'vendor-docs'
  AND app.is_admin()
);

CREATE POLICY vendor_docs_owner_delete_pending
ON storage.objects FOR DELETE
TO authenticated
USING (
  bucket_id = 'vendor-docs'
  AND (
    app.is_admin()
    OR (
      (storage.foldername(name))[2] = app.current_vendor_id()::text
      AND EXISTS (
        SELECT 1 FROM app.vendors v
        WHERE v.id = app.current_vendor_id()
          AND v.status IN ('pending_review','rejected')
      )
    )
  )
);

-- Consultation attachments. Direct object access is limited to booking participants.
-- Path: bookings/{booking_id}/{uuid}.{safe_extension}
CREATE POLICY consult_attachments_participant_read
ON storage.objects FOR SELECT
TO authenticated
USING (
  bucket_id = 'consult-attachments'
  AND (storage.foldername(name))[1] = 'bookings'
  AND EXISTS (
    SELECT 1 FROM app.bookings b
    WHERE b.id::text = (storage.foldername(name))[2]
      AND (
        b.client_user_id = app.current_user_id()
        OR b.specialist_id = app.current_specialist_id()
      )
  )
);

CREATE POLICY consult_attachments_participant_insert
ON storage.objects FOR INSERT
TO authenticated
WITH CHECK (
  bucket_id = 'consult-attachments'
  AND (storage.foldername(name))[1] = 'bookings'
  AND EXISTS (
    SELECT 1 FROM app.bookings b
    WHERE b.id::text = (storage.foldername(name))[2]
      AND b.status IN ('confirmed','in_progress')
      AND (
        b.client_user_id = app.current_user_id()
        OR b.specialist_id = app.current_specialist_id()
      )
  )
);

CREATE POLICY consult_attachments_participant_delete
ON storage.objects FOR DELETE
TO authenticated
USING (
  bucket_id = 'consult-attachments'
  AND (storage.foldername(name))[1] = 'bookings'
  AND EXISTS (
    SELECT 1 FROM app.bookings b
    WHERE b.id::text = (storage.foldername(name))[2]
      AND (
        b.client_user_id = app.current_user_id()
        OR b.specialist_id = app.current_specialist_id()
      )
      AND b.status NOT IN ('completed','refunded')
  )
);