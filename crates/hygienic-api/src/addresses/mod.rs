use axum::{extract::State, Json};
use validator::Validate;

use crate::{
    app::AppState,
    db::rls::{enrich_user_context, set_request_context},
    error::ApiError,
    http::{extract::Authenticated, response::ApiOk},
    phone,
};

pub mod dto;
use dto::*;

pub async fn list_delivery_zones(
    State(state): State<AppState>,
) -> Result<Json<ApiOk<Vec<DeliveryZoneDto>>>, ApiError> {
    let rows = sqlx::query_as::<_, DeliveryZoneDto>(
        "SELECT id, name, division::text AS division, fee_ugx, cod_allowed
         FROM app.delivery_zones WHERE is_active ORDER BY division::text, name",
    )
    .fetch_all(&state.pool)
    .await?;
    Ok(Json(ApiOk::new(rows)))
}

pub async fn list_addresses(
    State(state): State<AppState>,
    Authenticated(ctx): Authenticated,
) -> Result<Json<ApiOk<Vec<AddressDto>>>, ApiError> {
    let mut tx = state.pool.begin().await?;
    let ctx = enrich_user_context(&mut tx, &ctx).await?;
    set_request_context(&mut tx, &ctx).await?;
    let user_id = ctx.user_id().ok_or(ApiError::Unauthorized)?;
    let rows = sqlx::query_as::<_, AddressDto>(
        "SELECT a.id, a.zone_id, a.label, a.recipient_name,
                a.recipient_phone_e164, a.landmark, a.street_detail, a.is_default,
                z.name AS zone_name, z.division::text AS division,
                z.fee_ugx, z.cod_allowed
         FROM app.addresses a
         JOIN app.delivery_zones z ON z.id = a.zone_id
         WHERE a.user_id = $1 AND z.is_active
         ORDER BY a.is_default DESC, a.created_at DESC",
    )
    .bind(user_id)
    .fetch_all(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok(Json(ApiOk::new(rows)))
}

pub async fn create_address(
    State(state): State<AppState>,
    Authenticated(ctx): Authenticated,
    Json(payload): Json<CreateAddressRequest>,
) -> Result<Json<ApiOk<AddressDto>>, ApiError> {
    payload.validate()?;
    let label = payload.label.trim();
    let recipient = payload.recipient_name.trim();
    let landmark = payload.landmark.trim();
    if label.is_empty() || recipient.is_empty() || landmark.len() < 3 {
        return Err(ApiError::Validation(
            "Check the address fields and try again.".into(),
        ));
    }
    let street = payload
        .street_detail
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty());
    let phone = phone::normalise_ug(&payload.phone)?;
    let mut tx = state.pool.begin().await?;
    let ctx = enrich_user_context(&mut tx, &ctx).await?;
    set_request_context(&mut tx, &ctx).await?;
    let user_id = ctx.user_id().ok_or(ApiError::Unauthorized)?;
    let zone_exists: bool = sqlx::query_scalar(
        "SELECT EXISTS(SELECT 1 FROM app.delivery_zones WHERE id = $1 AND is_active)",
    )
    .bind(payload.zone_id)
    .fetch_one(&mut *tx)
    .await?;
    if !zone_exists {
        return Err(ApiError::Validation(
            "Choose an active delivery area.".into(),
        ));
    }
    let has_address: bool =
        sqlx::query_scalar("SELECT EXISTS(SELECT 1 FROM app.addresses WHERE user_id = $1)")
            .bind(user_id)
            .fetch_one(&mut *tx)
            .await?;
    let row = sqlx::query_as::<_, AddressDto>(
        "WITH inserted AS (
           INSERT INTO app.addresses
             (user_id, zone_id, label, recipient_name, recipient_phone_e164,
              landmark, street_detail, is_default)
           VALUES ($1,$2,$3,$4,$5,$6,$7,$8)
           RETURNING *
         )
         SELECT a.id, a.zone_id, a.label, a.recipient_name,
                a.recipient_phone_e164, a.landmark, a.street_detail, a.is_default,
                z.name AS zone_name, z.division::text AS division,
                z.fee_ugx, z.cod_allowed
         FROM inserted a JOIN app.delivery_zones z ON z.id = a.zone_id",
    )
    .bind(user_id)
    .bind(payload.zone_id)
    .bind(label)
    .bind(recipient)
    .bind(phone)
    .bind(landmark)
    .bind(street)
    .bind(!has_address)
    .fetch_one(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok(Json(ApiOk::new(row)))
}
