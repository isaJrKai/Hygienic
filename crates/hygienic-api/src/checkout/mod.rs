use crate::{
    app::AppState,
    checkout::dto::*,
    db::{
        idempotency,
        rls::{enrich_user_context, set_request_context},
    },
    error::ApiError,
    http::{
        extract::{Authenticated, IdempotencyKey},
        response::ApiOk,
    },
};
use axum::{extract::State, Json};
use validator::Validate;
pub mod dto;
pub mod service;

pub async fn checkout(
    State(state): State<AppState>,
    Authenticated(ctx): Authenticated,
    IdempotencyKey(key): IdempotencyKey,
    Json(payload): Json<CheckoutRequest>,
) -> Result<Json<ApiOk<CheckoutResponse>>, ApiError> {
    payload.validate()?;
    if !payload.payer_phone_e164.starts_with('+')
        || !payload.payer_phone_e164[1..]
            .chars()
            .all(|c| c.is_ascii_digit())
    {
        return Err(ApiError::Validation(
            "payer_phone_e164 must be in international E.164 format".into(),
        ));
    }
    let encoded =
        serde_json::to_vec(&payload).map_err(|e| ApiError::Internal(anyhow::anyhow!(e)))?;
    let body_hash = idempotency::request_hash(&encoded);
    let mut tx = state.pool.begin().await?;
    let ctx = enrich_user_context(&mut tx, &ctx).await?;
    set_request_context(&mut tx, &ctx).await?;
    if let Some(key) = &key {
        if let Some(saved) = idempotency::reserve(&mut tx, &ctx, key, &body_hash).await? {
            let response: CheckoutResponse = serde_json::from_value(saved)
                .map_err(|e| ApiError::Internal(anyhow::anyhow!(e)))?;
            tx.commit().await?;
            return Ok(Json(ApiOk::new(response)));
        }
    }
    let response = service::checkout(&mut tx, &state.settings, &ctx, payload).await?;
    if let Some(key) = &key {
        let body =
            serde_json::to_value(&response).map_err(|e| ApiError::Internal(anyhow::anyhow!(e)))?;
        idempotency::store_response(&mut tx, &ctx, key, 200, &body).await?;
    }
    tx.commit().await?;
    Ok(Json(ApiOk::new(response)))
}
