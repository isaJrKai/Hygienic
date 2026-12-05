use sqlx::{Postgres, Transaction};
use uuid::Uuid;

use crate::{
    auth::context::RequestContext,
    error::ApiError,
    vendor::dto::{VendorOrderDto, VendorOrderStatusRequest},
};

pub async fn list_orders(
    tx: &mut Transaction<'_, Postgres>,
    vendor_id: Uuid,
    status: Option<String>,
    limit: i64,
    offset: i64,
) -> Result<Vec<VendorOrderDto>, ApiError> {
    let rows = sqlx::query_as!(
        VendorOrderDto,
        r#"
        SELECT id, order_number, status, payment_method, total_ugx,
               vendor_net_ugx, placed_at, version, discreet_packaging
        FROM app.orders
        WHERE vendor_id = $1
          AND ($2::text IS NULL OR status = $2)
        ORDER BY placed_at DESC
        LIMIT $3 OFFSET $4
        "#,
        vendor_id,
        status,
        limit,
        offset
    )
    .fetch_all(&mut **tx)
    .await?;

    Ok(rows)
}

pub async fn set_status(
    tx: &mut Transaction<'_, Postgres>,
    _ctx: &RequestContext,
    vendor_id: Uuid,
    order_id: Uuid,
    payload: VendorOrderStatusRequest,
) -> Result<VendorOrderDto, ApiError> {
    let allowed = ["packing", "out_for_delivery", "cancelled"];
    if !allowed.contains(&payload.status.as_str()) {
        return Err(ApiError::Validation(
            "a shop can only move an order to packing, out_for_delivery or cancelled".to_string(),
        ));
    }

    let before = sqlx::query!(
        r#"
        SELECT status, version FROM app.orders
        WHERE id = $1 AND vendor_id = $2
        FOR UPDATE
        "#,
        order_id,
        vendor_id
    )
    .fetch_optional(&mut **tx)
    .await?
    .ok_or(ApiError::NotFound)?;

    if before.version != payload.expected_version {
        return Err(ApiError::Conflict(
            "this order changed while you were viewing it. Refresh and try again.".to_string(),
        ));
    }

    let updated = sqlx::query_as!(
        VendorOrderDto,
        r#"
        UPDATE app.orders
           SET status = $3,
               cancel_reason = COALESCE($4, cancel_reason)
         WHERE id = $1 AND vendor_id = $2 AND version = $5
         RETURNING id, order_number, status, payment_method, total_ugx,
                   vendor_net_ugx, placed_at, version, discreet_packaging
        "#,
        order_id,
        vendor_id,
        payload.status,
        payload.reason,
        payload.expected_version
    )
    .fetch_optional(&mut **tx)
    .await
    .map_err(map_transition_error)?
    .ok_or(ApiError::Conflict(
        "order was modified concurrently".to_string(),
    ))?;

    sqlx::query("SELECT app.record_vendor_order_status($1, $2, $3, $4)")
        .bind(order_id)
        .bind(vendor_id)
        .bind(&before.status)
        .bind(&payload.status)
        .execute(&mut **tx)
        .await?;

    Ok(updated)
}

fn map_transition_error(e: sqlx::Error) -> ApiError {
    match &e {
        sqlx::Error::Database(db) => match db.code().as_deref() {
            Some("23514") => {
                ApiError::Validation("that status change is not allowed for this order".to_string())
            }
            Some("42501") => ApiError::Forbidden,
            _ => ApiError::Database(e),
        },
        _ => ApiError::Database(e),
    }
}
