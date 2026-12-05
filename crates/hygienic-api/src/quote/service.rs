use crate::{
    auth::context::RequestContext, cart::repo as cart_repo, config::Settings, error::ApiError,
    quote::dto::*,
};
use chrono::{Duration, Utc};
use sqlx::{Postgres, Transaction};
use uuid::Uuid;

pub async fn create_quote(
    tx: &mut Transaction<'_, Postgres>,
    settings: &Settings,
    ctx: &RequestContext,
    payload: CreateQuoteRequest,
) -> Result<CreateQuoteResponse, ApiError> {
    let user_id = ctx.user_id().ok_or(ApiError::Unauthorized)?;

    let requires_human_confirmation = if let Some(agent_id) = ctx.agent_id() {
        sqlx::query_scalar!(
            r#"SELECT requires_confirmation
                 FROM app.agents
                WHERE id = $1 AND owner_user_id = $2
                  AND status = 'active' AND expires_at > now()"#,
            agent_id,
            user_id
        )
        .fetch_optional(&mut **tx)
        .await?
        .ok_or(ApiError::Unauthorized)?
    } else {
        true
    };
    let cart_id = cart_repo::get_or_create_cart(tx, ctx).await?;
    let address = sqlx::query!(
        r#"SELECT a.id, z.fee_ugx, z.cod_allowed
             FROM app.addresses a JOIN app.delivery_zones z ON z.id = a.zone_id
            WHERE a.id = $1 AND a.user_id = $2 AND z.is_active"#,
        payload.address_id,
        user_id
    )
    .fetch_optional(&mut **tx)
    .await?
    .ok_or(ApiError::NotFound)?;

    if payload.payment_method.as_db() == "cash_on_delivery" && !address.cod_allowed {
        return Err(ApiError::Validation(
            "cash on delivery is not available for this zone".into(),
        ));
    }

    let rows = sqlx::query!(
        r#"SELECT pv.id AS variant_id, p.id AS product_id, v.id AS vendor_id, v.name AS vendor_name,
                  p.name AS product_name, pv.label AS variant_label, ci.qty, pv.price_ugx,
                  GREATEST(pv.stock_qty - pv.reserved_qty, 0)::int AS available_qty
             FROM app.cart_items ci
             JOIN app.product_variants pv ON pv.id = ci.variant_id
             JOIN app.products p ON p.id = pv.product_id
             JOIN app.vendors v ON v.id = pv.vendor_id
            WHERE ci.cart_id = $1 AND pv.is_active AND p.status = 'active' AND p.deleted_at IS NULL
              AND v.status = 'approved' AND v.deleted_at IS NULL
            ORDER BY v.id, p.name"#,
        cart_id
    )
    .fetch_all(&mut **tx)
    .await?;

    if rows.is_empty() {
        return Err(ApiError::Validation("cart is empty".into()));
    }
    if rows.len() > settings.security.max_checkout_lines {
        return Err(ApiError::Validation("cart has too many lines".into()));
    }

    let mut lines = Vec::with_capacity(rows.len());
    for row in rows {
        if row.available_qty.unwrap_or(0) < row.qty {
            return Err(ApiError::Conflict(format!(
                "{} is no longer available in the requested quantity",
                row.product_name
            )));
        }
        let line_total = row
            .price_ugx
            .checked_mul(i64::from(row.qty))
            .ok_or_else(|| ApiError::Conflict("line total exceeds supported amount".into()))?;
        lines.push(QuoteLine {
            variant_id: row.variant_id,
            product_id: row.product_id,
            vendor_id: row.vendor_id,
            product_name: row.product_name,
            variant_label: row.variant_label,
            qty: row.qty,
            unit_price_ugx: row.price_ugx,
            line_total_ugx: line_total,
        });
    }

    let mut per_vendor: Vec<QuoteVendorTotal> = Vec::new();
    for line in &lines {
        if let Some(total) = per_vendor
            .iter_mut()
            .find(|v| v.vendor_id == line.vendor_id)
        {
            total.subtotal_ugx = total
                .subtotal_ugx
                .checked_add(line.line_total_ugx)
                .ok_or_else(|| {
                    ApiError::Conflict("vendor subtotal exceeds supported amount".into())
                })?;
            total.total_ugx = total
                .subtotal_ugx
                .checked_add(total.delivery_fee_ugx)
                .ok_or_else(|| {
                    ApiError::Conflict("vendor total exceeds supported amount".into())
                })?;
        } else {
            let vendor_name =
                sqlx::query!("SELECT name FROM app.vendors WHERE id = $1", line.vendor_id)
                    .fetch_one(&mut **tx)
                    .await?
                    .name;
            let total_ugx = line
                .line_total_ugx
                .checked_add(address.fee_ugx)
                .ok_or_else(|| {
                    ApiError::Conflict("vendor total exceeds supported amount".into())
                })?;
            per_vendor.push(QuoteVendorTotal {
                vendor_id: line.vendor_id,
                vendor_name,
                subtotal_ugx: line.line_total_ugx,
                delivery_fee_ugx: address.fee_ugx,
                total_ugx,
            });
        }
    }
    let grand_total_ugx = per_vendor
        .iter()
        .try_fold(0_i64, |sum, v| sum.checked_add(v.total_ugx))
        .ok_or_else(|| ApiError::Conflict("quote total exceeds supported amount".into()))?;
    let expires_at = Utc::now() + Duration::minutes(settings.security.quote_ttl_minutes.max(1));
    let quote_id = Uuid::new_v4();
    let lines_json =
        serde_json::to_value(&lines).map_err(|e| ApiError::Internal(anyhow::anyhow!(e)))?;
    let vendor_json =
        serde_json::to_value(&per_vendor).map_err(|e| ApiError::Internal(anyhow::anyhow!(e)))?;

    sqlx::query!(
        r#"INSERT INTO app.quotes
             (id, cart_id, user_id, agent_id, address_id, payment_method, lines, per_vendor,
              grand_total_ugx, requires_human_confirmation, expires_at)
           VALUES ($1, $2, $3, app.current_agent_id(), $4, $5, $6, $7, $8, $9, $10)"#,
        quote_id,
        cart_id,
        user_id,
        payload.address_id,
        payload.payment_method.as_db(),
        lines_json,
        vendor_json,
        grand_total_ugx,
        requires_human_confirmation,
        expires_at
    )
    .execute(&mut **tx)
    .await?;

    Ok(CreateQuoteResponse {
        quote_id,
        expires_at,
        requires_human_confirmation,
        lines,
        per_vendor,
        grand_total_ugx,
    })
}

pub async fn confirm_quote(
    tx: &mut Transaction<'_, Postgres>,
    ctx: &RequestContext,
    quote_id: Uuid,
) -> Result<ConfirmQuoteResponse, ApiError> {
    let user_id = ctx.user_id().ok_or(ApiError::Unauthorized)?;
    let now = Utc::now();
    let row = sqlx::query!(
        r#"UPDATE app.quotes SET status = 'confirmed', confirmed_by_user_at = $3
            WHERE id = $1 AND user_id = $2 AND status = 'open' AND expires_at > now()
            RETURNING id, status, confirmed_by_user_at"#,
        quote_id,
        user_id,
        now
    )
    .fetch_optional(&mut **tx)
    .await?
    .ok_or(ApiError::Conflict(
        "quote is expired, cancelled, consumed or not found".into(),
    ))?;
    Ok(ConfirmQuoteResponse {
        quote_id: row.id,
        status: row.status,
        confirmed_by_user_at: row.confirmed_by_user_at.unwrap_or(now),
    })
}
