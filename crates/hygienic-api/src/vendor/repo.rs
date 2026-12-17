use sqlx::{Postgres, Transaction};
use uuid::Uuid;

use crate::{auth::context::RequestContext, error::ApiError, phone, vendor::dto::*};

pub async fn create_vendor(
    tx: &mut Transaction<'_, Postgres>,
    ctx: &RequestContext,
    payload: CreateVendorRequest,
) -> Result<VendorDto, ApiError> {
    let user_id = ctx.user_id().ok_or(ApiError::Unauthorized)?;
    let contact = phone::normalise_ug(&payload.contact_phone)?;
    let slug = payload.slug.to_lowercase();

    let existing = sqlx::query!(
        "SELECT 1 AS present FROM app.vendor_members WHERE user_id = $1 LIMIT 1",
        user_id
    )
    .fetch_optional(&mut **tx)
    .await?;

    if existing.is_some() {
        return Err(ApiError::Conflict(
            "this account already belongs to a shop".to_string(),
        ));
    }

    let vendor = sqlx::query!(
        r#"
        INSERT INTO app.vendors
          (slug, name, tagline, description, owner_user_id, division,
           pickup_address, contact_phone_e164)
        VALUES ($1::text,$2,$3,$4,$5,$6,$7,$8)
        RETURNING id AS "id!", slug::text AS "slug!", name AS "name!", status::text AS "status!", division::text AS "division!", tagline,
                  description, pickup_address AS "pickup_address!", commission_bps AS "commission_bps!", agent_visible AS "agent_visible!"
        "#,
        slug,
        payload.name,
        payload.tagline,
        payload.description,
        user_id,
        payload.division,
        payload.pickup_address,
        contact
    )
    .fetch_one(&mut **tx)
    .await
    .map_err(|e| match &e {
        sqlx::Error::Database(db) if db.constraint() == Some("vendors_slug_key") => {
            ApiError::Conflict("that shop address is already taken".to_string())
        }
        _ => ApiError::Database(e),
    })?;

    sqlx::query!(
        r#"
        INSERT INTO app.vendor_members (vendor_id, user_id, member_role)
        VALUES ($1, $2, 'owner')
        "#,
        vendor.id,
        user_id
    )
    .execute(&mut **tx)
    .await?;

    sqlx::query("SELECT app.record_vendor_created($1)")
        .bind(vendor.id)
        .execute(&mut **tx)
        .await?;

    Ok(VendorDto {
        id: vendor.id,
        slug: vendor.slug,
        name: vendor.name,
        status: vendor.status,
        division: vendor.division,
        tagline: vendor.tagline,
        description: vendor.description,
        pickup_address: vendor.pickup_address,
        commission_bps: vendor.commission_bps,
        agent_visible: vendor.agent_visible,
    })
}

pub async fn update_vendor(
    tx: &mut Transaction<'_, Postgres>,
    vendor_id: Uuid,
    payload: UpdateVendorRequest,
) -> Result<VendorDto, ApiError> {
    let contact = match payload.contact_phone {
        Some(ref raw) => Some(phone::normalise_ug(raw)?),
        None => None,
    };

    let vendor = sqlx::query!(
        r#"
        UPDATE app.vendors
           SET name = COALESCE($2, name),
               tagline = COALESCE($3, tagline),
               description = COALESCE($4, description),
               pickup_address = COALESCE($5, pickup_address),
               contact_phone_e164 = COALESCE($6, contact_phone_e164),
               agent_visible = COALESCE($7, agent_visible)
         WHERE id = $1
         RETURNING id AS "id!", slug::text AS "slug!", name AS "name!", status::text AS "status!", division::text AS "division!", tagline,
                   description, pickup_address AS "pickup_address!", commission_bps AS "commission_bps!", agent_visible AS "agent_visible!"
        "#,
        vendor_id,
        payload.name,
        payload.tagline,
        payload.description,
        payload.pickup_address,
        contact,
        payload.agent_visible
    )
    .fetch_optional(&mut **tx)
    .await?
    .ok_or(ApiError::NotFound)?;

    Ok(VendorDto {
        id: vendor.id,
        slug: vendor.slug,
        name: vendor.name,
        status: vendor.status,
        division: vendor.division,
        tagline: vendor.tagline,
        description: vendor.description,
        pickup_address: vendor.pickup_address,
        commission_bps: vendor.commission_bps,
        agent_visible: vendor.agent_visible,
    })
}

pub async fn dashboard(
    tx: &mut Transaction<'_, Postgres>,
    vendor_id: Uuid,
) -> Result<VendorDashboardDto, ApiError> {
    let row = sqlx::query_as!(
        VendorDashboardDto,
        r#"
        SELECT vendor_id AS "vendor_id!",
               name AS "name!",
               status AS "status!",
               active_products AS "active_products!",
               orders_to_fulfil AS "orders_to_fulfil!",
               orders_in_transit AS "orders_in_transit!",
               low_stock_variants AS "low_stock_variants!",
               payable_balance_ugx AS "payable_balance_ugx!"
        FROM app.vendor_dashboard
        WHERE vendor_id = $1
        "#,
        vendor_id
    )
    .fetch_optional(&mut **tx)
    .await?
    .ok_or(ApiError::NotFound)?;

    Ok(row)
}

pub async fn create_product(
    tx: &mut Transaction<'_, Postgres>,
    vendor_id: Uuid,
    payload: UpsertProductRequest,
) -> Result<ProductAdminDto, ApiError> {
    let slug = payload.slug.to_lowercase();

    let row = sqlx::query_as!(
        ProductAdminDto,
        r#"
        INSERT INTO app.products
          (vendor_id, category_id, slug, name, brand, description,
           ingredients, usage_notes, attributes, agent_visible, status)
        VALUES ($1,$2,$3::text,$4,$5,$6,$7,$8,COALESCE($9,'{}'::jsonb),$10,'draft')
        RETURNING id AS "id!", slug::text AS "slug!", name AS "name!", status::text AS "status!", category_id AS "category_id!",
                  agent_visible AS "agent_visible!", updated_at AS "updated_at!"
        "#,
        vendor_id,
        payload.category_id,
        slug,
        payload.name,
        payload.brand,
        payload.description,
        payload.ingredients,
        payload.usage_notes,
        payload.attributes,
        payload.agent_visible
    )
    .fetch_one(&mut **tx)
    .await
    .map_err(|e| match &e {
        sqlx::Error::Database(db) if db.constraint() == Some("products_vendor_id_slug_key") => {
            ApiError::Conflict("you already have a product with that address".to_string())
        }
        _ => ApiError::Database(e),
    })?;

    Ok(row)
}

pub async fn update_product(
    tx: &mut Transaction<'_, Postgres>,
    vendor_id: Uuid,
    product_id: Uuid,
    payload: UpsertProductRequest,
) -> Result<ProductAdminDto, ApiError> {
    let slug = payload.slug.to_lowercase();

    let row = sqlx::query_as!(
        ProductAdminDto,
        r#"
        UPDATE app.products
           SET category_id = $3,
               slug = $4::text,
               name = $5,
               brand = $6,
               description = $7,
               ingredients = $8,
               usage_notes = $9,
               attributes = COALESCE($10,'{}'::jsonb),
               agent_visible = $11,
               status = CASE WHEN status = 'active' THEN 'pending_review' ELSE status END
         WHERE id = $2 AND vendor_id = $1 AND deleted_at IS NULL
         RETURNING id AS "id!", slug::text AS "slug!", name AS "name!", status::text AS "status!", category_id AS "category_id!",
                   agent_visible AS "agent_visible!", updated_at AS "updated_at!"
        "#,
        vendor_id,
        product_id,
        payload.category_id,
        slug,
        payload.name,
        payload.brand,
        payload.description,
        payload.ingredients,
        payload.usage_notes,
        payload.attributes,
        payload.agent_visible
    )
    .fetch_optional(&mut **tx)
    .await?
    .ok_or(ApiError::NotFound)?;

    Ok(row)
}

pub async fn set_product_status(
    tx: &mut Transaction<'_, Postgres>,
    vendor_id: Uuid,
    product_id: Uuid,
    status: &str,
) -> Result<ProductAdminDto, ApiError> {
    let requested = match status {
        "draft" | "archived" => status,
        "pending_review" => "pending_review",
        "active" => "pending_review", // vendors request publication; admins approve
        other => {
            return Err(ApiError::Validation(format!(
                "status '{other}' cannot be set by a vendor"
            )))
        }
    };

    let has_variant = sqlx::query!(
        r#"
        SELECT 1 AS present FROM app.product_variants
        WHERE product_id = $1 AND is_active LIMIT 1
        "#,
        product_id
    )
    .fetch_optional(&mut **tx)
    .await?;

    if requested == "pending_review" && has_variant.is_none() {
        return Err(ApiError::Validation(
            "add at least one active size or pack before requesting publication".to_string(),
        ));
    }

    let row = sqlx::query_as!(
        ProductAdminDto,
        r#"
        UPDATE app.products
           SET status = $3
         WHERE id = $2 AND vendor_id = $1 AND deleted_at IS NULL
         RETURNING id, slug::text AS "slug!", name, status, category_id,
                   agent_visible, updated_at
        "#,
        vendor_id,
        product_id,
        requested
    )
    .fetch_optional(&mut **tx)
    .await?
    .ok_or(ApiError::NotFound)?;

    Ok(row)
}

pub async fn upsert_variant(
    tx: &mut Transaction<'_, Postgres>,
    vendor_id: Uuid,
    product_id: Uuid,
    variant_id: Option<Uuid>,
    payload: UpsertVariantRequest,
) -> Result<VariantAdminDto, ApiError> {
    if let Some(compare) = payload.compare_at_ugx {
        if compare <= payload.price_ugx {
            return Err(ApiError::Validation(
                "the compare-at price must be higher than the selling price".to_string(),
            ));
        }
    }

    let row = match variant_id {
        Some(id) => sqlx::query_as!(
            VariantAdminDto,
            r#"
            UPDATE app.product_variants
               SET sku = $4, label = $5, price_ugx = $6, compare_at_ugx = $7,
                   low_stock_threshold = $8, weight_grams = $9, barcode = $10,
                   expiry_date = $11, batch_number = $12, is_active = $13
             WHERE id = $3 AND product_id = $2 AND vendor_id = $1
             RETURNING id, sku, label, price_ugx, stock_qty, reserved_qty, is_active
            "#,
            vendor_id,
            product_id,
            id,
            payload.sku,
            payload.label,
            payload.price_ugx,
            payload.compare_at_ugx,
            payload.low_stock_threshold,
            payload.weight_grams,
            payload.barcode,
            payload.expiry_date,
            payload.batch_number,
            payload.is_active
        )
        .fetch_optional(&mut **tx)
        .await?
        .ok_or(ApiError::NotFound)?,

        None => sqlx::query_as!(
            VariantAdminDto,
            r#"
            INSERT INTO app.product_variants
              (product_id, vendor_id, sku, label, price_ugx, compare_at_ugx,
               stock_qty, low_stock_threshold, weight_grams, barcode,
               expiry_date, batch_number, is_active)
            VALUES ($2,$1,$3,$4,$5,$6,$7,$8,$9,$10,$11,$12,$13)
            RETURNING id, sku, label, price_ugx, stock_qty, reserved_qty, is_active
            "#,
            vendor_id,
            product_id,
            payload.sku,
            payload.label,
            payload.price_ugx,
            payload.compare_at_ugx,
            payload.stock_qty,
            payload.low_stock_threshold,
            payload.weight_grams,
            payload.barcode,
            payload.expiry_date,
            payload.batch_number,
            payload.is_active
        )
        .fetch_one(&mut **tx)
        .await
        .map_err(|e| match &e {
            sqlx::Error::Database(db)
                if db.constraint() == Some("product_variants_vendor_id_sku_key") =>
            {
                ApiError::Conflict("that SKU is already used in your shop".to_string())
            }
            _ => ApiError::Database(e),
        })?,
    };

    Ok(row)
}

pub async fn adjust_stock(
    tx: &mut Transaction<'_, Postgres>,
    ctx: &RequestContext,
    vendor_id: Uuid,
    variant_id: Uuid,
    payload: AdjustStockRequest,
) -> Result<VariantAdminDto, ApiError> {
    let reason = match payload.reason.as_str() {
        "restock" | "adjustment" | "damage" | "return" | "expired" => payload.reason.clone(),
        _ => {
            return Err(ApiError::Validation(
                "reason must be restock, adjustment, damage, return or expired".to_string(),
            ))
        }
    };

    if payload.delta == 0 {
        return Err(ApiError::Validation("delta cannot be zero".to_string()));
    }

    let row = sqlx::query_as!(
        VariantAdminDto,
        r#"
        UPDATE app.product_variants
           SET stock_qty = GREATEST(stock_qty + $3, reserved_qty)
         WHERE id = $2 AND vendor_id = $1
         RETURNING id, sku, label, price_ugx, stock_qty, reserved_qty, is_active
        "#,
        vendor_id,
        variant_id,
        payload.delta
    )
    .fetch_optional(&mut **tx)
    .await?
    .ok_or(ApiError::NotFound)?;

    sqlx::query!(
        r#"
        INSERT INTO app.inventory_movements
          (variant_id, vendor_id, delta, reason, actor_user_id, note)
        VALUES ($1,$2,$3,$4,$5,$6)
        "#,
        variant_id,
        vendor_id,
        payload.delta,
        reason,
        ctx.user_id(),
        payload.note
    )
    .execute(&mut **tx)
    .await?;

    Ok(row)
}

pub async fn register_image(
    tx: &mut Transaction<'_, Postgres>,
    vendor_id: Uuid,
    product_id: Uuid,
    payload: RegisterImageRequest,
) -> Result<(), ApiError> {
    let expected_prefix = format!("vendors/{vendor_id}/products/{product_id}/");

    if !payload.object_key.starts_with(&expected_prefix) {
        return Err(ApiError::Forbidden);
    }

    let count = sqlx::query!(
        "SELECT count(*) AS total FROM app.product_images WHERE product_id = $1",
        product_id
    )
    .fetch_one(&mut **tx)
    .await?
    .total
    .unwrap_or(0);

    if count >= 8 {
        return Err(ApiError::Validation(
            "a product can have at most 8 photos".to_string(),
        ));
    }

    sqlx::query!(
        r#"
        INSERT INTO app.product_images
          (product_id, vendor_id, object_key, alt_text, width_px, height_px, bytes, sort_order)
        VALUES ($1,$2,$3,$4,$5,$6,$7,$8)
        "#,
        product_id,
        vendor_id,
        payload.object_key,
        payload.alt_text,
        payload.width_px,
        payload.height_px,
        payload.bytes,
        payload.sort_order
    )
    .execute(&mut **tx)
    .await?;

    Ok(())
}

pub async fn request_payout_destination(
    tx: &mut Transaction<'_, Postgres>,
    ctx: &RequestContext,
    vendor_id: Uuid,
    payload: PayoutDestinationRequest,
) -> Result<(), ApiError> {
    let new_phone = phone::normalise_ug(&payload.phone)?;
    let network = match payload.network.as_str() {
        "mtn" | "airtel" => payload.network.clone(),
        _ => {
            return Err(ApiError::Validation(
                "network must be mtn or airtel".to_string(),
            ))
        }
    };

    let current = sqlx::query!(
        "SELECT payout_phone_e164 FROM app.vendors WHERE id = $1",
        vendor_id
    )
    .fetch_one(&mut **tx)
    .await?;

    let change = sqlx::query!(
        r#"
        INSERT INTO app.payout_destination_changes
          (vendor_id, old_phone_e164, new_phone_e164, new_network, requested_by)
        VALUES ($1,$2,$3,$4,$5)
        RETURNING id AS "id!"
        "#,
        vendor_id,
        current.payout_phone_e164,
        new_phone,
        network,
        ctx.user_id().ok_or(ApiError::Unauthorized)?
    )
    .fetch_one(&mut **tx)
    .await?;

    sqlx::query("SELECT app.enqueue_vendor_payout_destination_change($1)")
        .bind(change.id)
        .execute(&mut **tx)
        .await?;

    Ok(())
}


pub async fn list_products(
    tx: &mut Transaction<'_, Postgres>,
    vendor_id: Uuid,
) -> Result<Vec<VendorProductListItemDto>, ApiError> {
    let rows = sqlx::query_as::<_, VendorProductListItemDto>(
        r#"
        SELECT p.id, p.slug::text AS slug, p.name, p.status::text AS status,
               p.category_id, p.brand, p.updated_at,
               COUNT(pv.id) FILTER (WHERE pv.is_active)::bigint AS variant_count,
               COALESCE(SUM(GREATEST(pv.stock_qty - pv.reserved_qty, 0))
                   FILTER (WHERE pv.is_active), 0)::bigint AS available_stock,
               MIN(pv.price_ugx) FILTER (WHERE pv.is_active) AS min_price_ugx,
               COALESCE(
                 jsonb_agg(jsonb_build_object(
                   'id', pv.id, 'sku', pv.sku, 'label', pv.label,
                   'price_ugx', pv.price_ugx, 'stock_qty', pv.stock_qty,
                   'reserved_qty', pv.reserved_qty, 'low_stock_threshold', pv.low_stock_threshold,
                   'is_active', pv.is_active
                 ) ORDER BY pv.created_at) FILTER (WHERE pv.id IS NOT NULL),
                 '[]'::jsonb
               ) AS variants
        FROM app.products p
        LEFT JOIN app.product_variants pv
          ON pv.product_id = p.id AND pv.vendor_id = p.vendor_id
        WHERE p.vendor_id = $1 AND p.deleted_at IS NULL
        GROUP BY p.id
        ORDER BY p.updated_at DESC
        LIMIT 100
        "#,
    )
    .bind(vendor_id)
    .fetch_all(&mut **tx)
    .await?;
    Ok(rows)
}
