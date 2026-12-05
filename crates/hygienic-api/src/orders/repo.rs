use sqlx::{Postgres, Transaction};
use uuid::Uuid;

use crate::{error::ApiError, orders::dto::*};

pub async fn list_orders(
    tx: &mut Transaction<'_, Postgres>,
    limit: i64,
    offset: i64,
) -> Result<Vec<OrderSummaryDto>, ApiError> {
    let rows = sqlx::query_as!(
        OrderSummaryDto,
        r#"SELECT o.id, o.order_number, o.vendor_id, v.name AS vendor_name,
                  o.status::text AS status, o.payment_method::text AS payment_method,
                  o.total_ugx, o.placed_at
             FROM app.orders o
             JOIN app.vendors v ON v.id = o.vendor_id
            ORDER BY o.placed_at DESC LIMIT $1 OFFSET $2"#,
        limit,
        offset
    )
    .fetch_all(&mut **tx)
    .await?;
    Ok(rows)
}

pub async fn get_order(
    tx: &mut Transaction<'_, Postgres>,
    order_id: Uuid,
) -> Result<Option<OrderDetailDto>, ApiError> {
    let row = sqlx::query!(
        r#"SELECT o.id, o.order_number, o.vendor_id, v.name AS vendor_name,
                  o.status::text AS status, o.payment_method::text AS payment_method,
                  o.subtotal_ugx, o.delivery_fee_ugx, o.total_ugx, o.address_snapshot, o.placed_at
             FROM app.orders o JOIN app.vendors v ON v.id = o.vendor_id
            WHERE o.id = $1"#,
        order_id
    )
    .fetch_optional(&mut **tx)
    .await?;
    let Some(o) = row else {
        return Ok(None);
    };

    let items = sqlx::query_as!(
        OrderItemDto,
        r#"SELECT product_id, variant_id, product_name, variant_label,
                  unit_price_ugx, qty, line_total_ugx
             FROM app.order_items WHERE order_id = $1 ORDER BY product_name"#,
        order_id
    )
    .fetch_all(&mut **tx)
    .await?;

    let payments = sqlx::query_as!(
        OrderPaymentDto,
        r#"SELECT id, provider::text AS provider, our_ref, amount_ugx,
                  status::text AS status
             FROM app.payments WHERE order_id = $1 ORDER BY initiated_at"#,
        order_id
    )
    .fetch_all(&mut **tx)
    .await?;

    Ok(Some(OrderDetailDto {
        id: o.id,
        order_number: o.order_number,
        vendor_id: o.vendor_id,
        vendor_name: o.vendor_name,
        status: o.status,
        payment_method: o.payment_method,
        subtotal_ugx: o.subtotal_ugx,
        delivery_fee_ugx: o.delivery_fee_ugx,
        total_ugx: o.total_ugx,
        address_snapshot: o.address_snapshot,
        placed_at: o.placed_at,
        items,
        payments,
    }))
}
