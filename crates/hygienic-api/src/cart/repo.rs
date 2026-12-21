use crate::{
    auth::context::RequestContext,
    cart::dto::{CartDto, CartItemDto},
    error::ApiError,
};
use sqlx::{Postgres, Row, Transaction};
use uuid::Uuid;

pub async fn get_or_create_cart(
    tx: &mut Transaction<'_, Postgres>,
    ctx: &RequestContext,
) -> Result<Uuid, ApiError> {
    let user_id = ctx.user_id().ok_or(ApiError::Unauthorized)?;

    if let Some(agent_id) = ctx.agent_id() {
        let existing = sqlx::query!(
            "SELECT id FROM app.carts WHERE user_id = $1 AND agent_id = $2 LIMIT 1",
            user_id,
            agent_id
        )
        .fetch_optional(&mut **tx)
        .await?;
        if let Some(row) = existing {
            return Ok(row.id);
        }

        let row = sqlx::query!(
            r#"INSERT INTO app.carts (user_id, agent_id) VALUES ($1, $2)
               ON CONFLICT (user_id, agent_id) WHERE user_id IS NOT NULL AND agent_id IS NOT NULL
               DO UPDATE SET updated_at = now() RETURNING id"#,
            user_id,
            agent_id
        )
        .fetch_one(&mut **tx)
        .await?;
        return Ok(row.id);
    }

    let existing = sqlx::query!(
        "SELECT id FROM app.carts WHERE user_id = $1 AND agent_id IS NULL LIMIT 1",
        user_id
    )
    .fetch_optional(&mut **tx)
    .await?;
    if let Some(row) = existing {
        return Ok(row.id);
    }

    let row = sqlx::query!(
        r#"INSERT INTO app.carts (user_id) VALUES ($1)
           ON CONFLICT (user_id) WHERE user_id IS NOT NULL AND agent_id IS NULL
           DO UPDATE SET updated_at = now() RETURNING id"#,
        user_id
    )
    .fetch_one(&mut **tx)
    .await?;
    Ok(row.id)
}

async fn lock_available_qty(
    tx: &mut Transaction<'_, Postgres>,
    variant_id: Uuid,
) -> Result<i32, ApiError> {
    let row = sqlx::query(
        r#"SELECT GREATEST(pv.stock_qty - pv.reserved_qty, 0)::int AS available_qty
             FROM app.product_variants pv
             JOIN app.products p ON p.id = pv.product_id
             JOIN app.vendors v ON v.id = pv.vendor_id
            WHERE pv.id = $1 AND pv.is_active AND p.status = 'active' AND p.deleted_at IS NULL
              AND v.status = 'approved' AND v.deleted_at IS NULL
            FOR UPDATE OF pv"#,
    )
    .bind(variant_id)
    .fetch_optional(&mut **tx)
    .await?
    .ok_or(ApiError::NotFound)?;

    Ok(row.try_get("available_qty")?)
}

pub async fn add_item(
    tx: &mut Transaction<'_, Postgres>,
    cart_id: Uuid,
    variant_id: Uuid,
    qty: i32,
) -> Result<(), ApiError> {
    // Lock the variant before reading the existing line so concurrent additions
    // cannot overwrite one another or exceed the currently available stock.
    let available_qty = lock_available_qty(tx, variant_id).await?;
    let existing_qty = sqlx::query_scalar::<_, i32>(
        "SELECT qty FROM app.cart_items WHERE cart_id = $1 AND variant_id = $2 FOR UPDATE",
    )
    .bind(cart_id)
    .bind(variant_id)
    .fetch_optional(&mut **tx)
    .await?
    .unwrap_or(0);

    let next_qty = existing_qty
        .checked_add(qty)
        .ok_or_else(|| ApiError::Conflict("cart quantity exceeds the supported amount".into()))?;

    if next_qty > 50 {
        return Err(ApiError::Conflict(
            "a maximum of 50 units can be added for one item".into(),
        ));
    }
    if available_qty < next_qty {
        return Err(ApiError::Conflict("not enough stock available".into()));
    }

    sqlx::query(
        r#"INSERT INTO app.cart_items (cart_id, variant_id, qty) VALUES ($1, $2, $3)
           ON CONFLICT (cart_id, variant_id)
           DO UPDATE SET qty = cart_items.qty + EXCLUDED.qty, added_at = now()"#,
    )
    .bind(cart_id)
    .bind(variant_id)
    .bind(qty)
    .execute(&mut **tx)
    .await?;

    sqlx::query!(
        "UPDATE app.carts SET updated_at = now() WHERE id = $1",
        cart_id
    )
    .execute(&mut **tx)
    .await?;
    Ok(())
}

pub async fn upsert_item(
    tx: &mut Transaction<'_, Postgres>,
    cart_id: Uuid,
    variant_id: Uuid,
    qty: i32,
) -> Result<(), ApiError> {
    let available_qty = lock_available_qty(tx, variant_id).await?;
    let existing_qty = sqlx::query_scalar::<_, i32>(
        "SELECT qty FROM app.cart_items WHERE cart_id = $1 AND variant_id = $2 FOR UPDATE",
    )
    .bind(cart_id)
    .bind(variant_id)
    .fetch_optional(&mut **tx)
    .await?
    .unwrap_or(0);
    // Always allow a customer to reduce an existing line, even when inventory
    // has since fallen below the quantity already in the bag.
    if qty > existing_qty && available_qty < qty {
        return Err(ApiError::Conflict("not enough stock available".into()));
    }

    sqlx::query!(
        r#"INSERT INTO app.cart_items (cart_id, variant_id, qty) VALUES ($1, $2, $3)
           ON CONFLICT (cart_id, variant_id) DO UPDATE SET qty = EXCLUDED.qty, added_at = now()"#,
        cart_id,
        variant_id,
        qty
    )
    .execute(&mut **tx)
    .await?;

    sqlx::query!(
        "UPDATE app.carts SET updated_at = now() WHERE id = $1",
        cart_id
    )
    .execute(&mut **tx)
    .await?;
    Ok(())
}
pub async fn delete_item(
    tx: &mut Transaction<'_, Postgres>,
    cart_id: Uuid,
    variant_id: Uuid,
) -> Result<(), ApiError> {
    sqlx::query!(
        "DELETE FROM app.cart_items WHERE cart_id = $1 AND variant_id = $2",
        cart_id,
        variant_id
    )
    .execute(&mut **tx)
    .await?;
    Ok(())
}
pub async fn clear_cart(tx: &mut Transaction<'_, Postgres>, cart_id: Uuid) -> Result<(), ApiError> {
    sqlx::query!("DELETE FROM app.cart_items WHERE cart_id = $1", cart_id)
        .execute(&mut **tx)
        .await?;
    Ok(())
}
pub async fn cart_detail(
    tx: &mut Transaction<'_, Postgres>,
    cart_id: Uuid,
) -> Result<CartDto, ApiError> {
    let items = sqlx::query_as!(
        CartItemDto,
        r#"SELECT pv.id AS variant_id, p.id AS product_id, v.id AS vendor_id, p.name AS product_name,
                  pv.label AS variant_label, pv.price_ugx AS "price_ugx!", ci.qty AS "qty!",
                  (pv.price_ugx * ci.qty)::bigint AS "line_total_ugx!",
                  GREATEST(pv.stock_qty - pv.reserved_qty, 0)::int AS "available_qty!",
                  (SELECT i.object_key FROM app.product_images i WHERE i.product_id = p.id
                   ORDER BY i.sort_order, i.created_at LIMIT 1) AS image_key
             FROM app.cart_items ci
             JOIN app.product_variants pv ON pv.id = ci.variant_id
             JOIN app.products p ON p.id = pv.product_id
             JOIN app.vendors v ON v.id = pv.vendor_id
            WHERE ci.cart_id = $1 ORDER BY ci.added_at"#,
        cart_id
    ).fetch_all(&mut **tx).await?;
    let subtotal_ugx = items
        .iter()
        .try_fold(0_i64, |sum, item| sum.checked_add(item.line_total_ugx))
        .ok_or_else(|| ApiError::Conflict("cart total exceeds supported amount".into()))?;
    Ok(CartDto {
        cart_id,
        items,
        subtotal_ugx,
    })
}
