use chrono::Utc;
use sqlx::{Postgres, Transaction};
use uuid::Uuid;
use crate::{
    auth::context::RequestContext, checkout::dto::*, config::Settings, error::ApiError, ids,
    quote::dto::{QuoteLine, QuoteVendorTotal},
};

pub async fn checkout(
    tx: &mut Transaction<'_, Postgres>, _settings: &Settings, ctx: &RequestContext, payload: CheckoutRequest,
) -> Result<CheckoutResponse, ApiError> {
    let user_id = ctx.user_id().ok_or(ApiError::Unauthorized)?;
    let quote = sqlx::query!(
        r#"SELECT q.id, q.cart_id, q.user_id, q.address_id, q.payment_method, q.lines, q.per_vendor,
                  q.grand_total_ugx, q.status, q.confirmed_by_user_at, q.expires_at, a.zone_id,
                  jsonb_build_object('recipient_name', a.recipient_name,
                    'recipient_phone_e164', a.recipient_phone_e164, 'landmark', a.landmark,
                    'street_detail', a.street_detail, 'zone_id', a.zone_id) AS address_snapshot
             FROM app.quotes q JOIN app.addresses a ON a.id = q.address_id
            WHERE q.id = $1 AND q.user_id = $2 FOR UPDATE"#,
        payload.quote_id, user_id
    ).fetch_optional(&mut **tx).await?.ok_or(ApiError::NotFound)?;

    if quote.status != "confirmed" { return Err(ApiError::Conflict("quote must be confirmed before checkout".into())); }
    if quote.expires_at < Utc::now() { return Err(ApiError::Conflict("quote has expired".into())); }
    if quote.confirmed_by_user_at.is_none() { return Err(ApiError::Conflict("quote requires human confirmation".into())); }

    let lines: Vec<QuoteLine> = serde_json::from_value(quote.lines).map_err(|e| ApiError::Internal(anyhow::anyhow!(e)))?;
    let vendors: Vec<QuoteVendorTotal> = serde_json::from_value(quote.per_vendor).map_err(|e| ApiError::Internal(anyhow::anyhow!(e)))?;
    if lines.is_empty() || vendors.is_empty() { return Err(ApiError::Conflict("quote has no purchasable lines".into())); }

    let mut created_orders = Vec::new();
    let mut created_payments = Vec::new();

    for vendor_total in &vendors {
        for line in lines.iter().filter(|l| l.vendor_id == vendor_total.vendor_id) {
            let stock = sqlx::query!(
                "SELECT stock_qty, reserved_qty, price_ugx FROM app.product_variants WHERE id = $1 FOR UPDATE",
                line.variant_id
            ).fetch_optional(&mut **tx).await?.ok_or(ApiError::NotFound)?;
            let available = stock.stock_qty - stock.reserved_qty;
            if available < line.qty {
                return Err(ApiError::Conflict(format!("{} is no longer available in the requested quantity", line.product_name)));
            }
            if stock.price_ugx != line.unit_price_ugx {
                return Err(ApiError::Conflict(format!("{} price changed. Please refresh your cart.", line.product_name)));
            }
        }

        let vendor = sqlx::query!("SELECT commission_bps FROM app.vendors WHERE id = $1 FOR UPDATE", vendor_total.vendor_id)
            .fetch_optional(&mut **tx).await?.ok_or(ApiError::NotFound)?;
        let commission_ugx = vendor_total.subtotal_ugx.checked_mul(i64::from(vendor.commission_bps))
            .ok_or_else(|| ApiError::Conflict("commission calculation exceeds supported amount".into()))? / 10_000;
        let vendor_net_ugx = vendor_total.subtotal_ugx.checked_sub(commission_ugx)
            .ok_or_else(|| ApiError::Conflict("vendor settlement calculation is invalid".into()))?;

        let order_id = Uuid::new_v4();
        let mut order_number = ids::public_order_number();
        let order_row = loop {
            match sqlx::query!(
                r#"INSERT INTO app.orders (
                     id, order_number, user_id, vendor_id, agent_id, status, payment_method,
                     subtotal_ugx, delivery_fee_ugx, total_ugx, commission_ugx, vendor_net_ugx,
                     address_snapshot, zone_id, customer_note, discreet_packaging
                   ) VALUES (
                     $1, $2, $3, $4, app.current_agent_id(), 'pending_payment', $5,
                     $6, $7, $8, $9, $10, $11, $12, $13, $14
                   ) RETURNING id, order_number, status"#,
                order_id, order_number, user_id, vendor_total.vendor_id, quote.payment_method,
                vendor_total.subtotal_ugx, vendor_total.delivery_fee_ugx, vendor_total.total_ugx,
                commission_ugx, vendor_net_ugx, quote.address_snapshot, quote.zone_id,
                payload.customer_note, payload.discreet_packaging
            ).fetch_one(&mut **tx).await {
                Ok(row) => break row,
                Err(sqlx::Error::Database(e)) if e.constraint() == Some("orders_order_number_key") => {
                    order_number = ids::public_order_number();
                }
                Err(e) => return Err(ApiError::Database(e)),
            }
        };

        for line in lines.iter().filter(|l| l.vendor_id == vendor_total.vendor_id) {
            sqlx::query!("UPDATE app.product_variants SET reserved_qty = reserved_qty + $2 WHERE id = $1", line.variant_id, line.qty)
                .execute(&mut **tx).await?;
            sqlx::query!(
                r#"INSERT INTO app.order_items
                     (order_id, vendor_id, variant_id, product_id, product_name, variant_label, unit_price_ugx, qty, line_total_ugx)
                   VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9)"#,
                order_id, vendor_total.vendor_id, line.variant_id, line.product_id,
                line.product_name, line.variant_label, line.unit_price_ugx, line.qty, line.line_total_ugx
            ).execute(&mut **tx).await?;
            sqlx::query!(
                r#"INSERT INTO app.inventory_movements (variant_id, vendor_id, delta, reason, order_id, actor_user_id, note)
                   VALUES ($1, $2, $3, 'sale', $4, $5, 'reserved at checkout')"#,
                line.variant_id, vendor_total.vendor_id, -line.qty, order_id, user_id
            ).execute(&mut **tx).await?;
        }

        sqlx::query!(
            r#"INSERT INTO app.outbox (topic, aggregate_id, payload)
               VALUES ('order.created', $1, jsonb_build_object('order_id', $1, 'vendor_id', $2, 'user_id', $3))"#,
            order_id, vendor_total.vendor_id, user_id
        ).execute(&mut **tx).await?;
        sqlx::query!(
            r#"INSERT INTO app.audit_log
                 (actor_user_id, actor_role, agent_id, vendor_id, action, entity_type, entity_id, after, request_id)
               VALUES ($1, app.current_role_name(), app.current_agent_id(), $2, 'order.created', 'order', $3,
                       jsonb_build_object('total_ugx', $4, 'payment_method', $5), current_setting('app.request_id', true))"#,
            user_id, vendor_total.vendor_id, order_id, vendor_total.total_ugx, quote.payment_method
        ).execute(&mut **tx).await?;

        created_orders.push(CheckoutOrderDto {
            order_id, order_number: order_row.order_number, vendor_id: vendor_total.vendor_id,
            total_ugx: vendor_total.total_ugx, status: order_row.status,
        });

        let provider = match quote.payment_method.as_str() {
            "mtn_momo" => "mtn_momo",
            "airtel_money" => "airtel_money",
            "cash_on_delivery" => "cash",
            other => return Err(ApiError::Validation(format!("unsupported payment method: {other}"))),
        };
        let payment_id = Uuid::new_v4();
        let our_ref = ids::payment_ref();
        let payment_status = if provider == "cash" { "pending" } else { "initiated" };

        sqlx::query!(
            r#"INSERT INTO app.payments (id, order_id, provider, our_ref, payer_phone_e164, amount_ugx, status)
               VALUES ($1,$2,$3,$4,$5,$6,$7)"#,
            payment_id, order_id, provider, our_ref, payload.payer_phone_e164, vendor_total.total_ugx, payment_status
        ).execute(&mut **tx).await?;
        sqlx::query!(
            r#"INSERT INTO app.outbox (topic, aggregate_id, payload)
               VALUES ('payment.initiate', $1, jsonb_build_object('payment_id', $1, 'order_id', $2, 'provider', $3))"#,
            payment_id, order_id, provider
        ).execute(&mut **tx).await?;

        created_payments.push(CheckoutPaymentDto {
            payment_id, order_id, provider: provider.to_string(), our_ref,
            amount_ugx: vendor_total.total_ugx, status: payment_status.to_string(),
        });
    }

    let order_ids: Vec<Uuid> = created_orders.iter().map(|o| o.order_id).collect();
    sqlx::query!("UPDATE app.quotes SET status = 'consumed', consumed_order_ids = $2 WHERE id = $1", payload.quote_id, &order_ids)
        .execute(&mut **tx).await?;
    sqlx::query!("DELETE FROM app.cart_items WHERE cart_id = $1", quote.cart_id).execute(&mut **tx).await?;

    Ok(CheckoutResponse {
        orders: created_orders, payments: created_payments,
        message: "Order created. Mobile-money payments remain pending until provider confirmation.".into(),
    })
}
