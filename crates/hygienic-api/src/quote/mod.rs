use axum::{
    extract::{Path, State},
    Json,
};
use uuid::Uuid;
use validator::Validate;

use crate::{
    app::AppState,
    db::{
        idempotency,
        rls::{enrich_user_context, set_request_context},
    },
    error::ApiError,
    http::{
        extract::{Authenticated, IdempotencyKey},
        response::ApiOk,
    },
    quote::dto::*,
};

pub mod dto;
pub mod service;

pub async fn create_quote(
    State(state): State<AppState>,
    Authenticated(ctx): Authenticated,
    IdempotencyKey(key): IdempotencyKey,
    Json(payload): Json<CreateQuoteRequest>,
) -> Result<Json<ApiOk<CreateQuoteResponse>>, ApiError> {
    payload.validate()?;
    let encoded =
        serde_json::to_vec(&payload).map_err(|e| ApiError::Internal(anyhow::anyhow!(e)))?;
    let body_hash = idempotency::request_hash(&encoded);

    let mut tx = state.pool.begin().await?;
    let ctx = enrich_user_context(&mut tx, &ctx).await?;
    set_request_context(&mut tx, &ctx).await?;

    if let Some(key) = &key {
        if let Some(saved) = idempotency::reserve(&mut tx, &ctx, key, &body_hash).await? {
            let response: CreateQuoteResponse = serde_json::from_value(saved)
                .map_err(|e| ApiError::Internal(anyhow::anyhow!(e)))?;
            tx.commit().await?;
            return Ok(Json(ApiOk::new(response)));
        }
    }

    let response = service::create_quote(&mut tx, &state.settings, &ctx, payload).await?;
    if let Some(key) = &key {
        let body =
            serde_json::to_value(&response).map_err(|e| ApiError::Internal(anyhow::anyhow!(e)))?;
        idempotency::store_response(&mut tx, &ctx, key, 200, &body).await?;
    }

    tx.commit().await?;
    Ok(Json(ApiOk::new(response)))
}

pub async fn confirm_quote(
    State(state): State<AppState>,
    Authenticated(ctx): Authenticated,
    Path(quote_id): Path<Uuid>,
) -> Result<Json<ApiOk<ConfirmQuoteResponse>>, ApiError> {
    let mut tx = state.pool.begin().await?;
    let ctx = enrich_user_context(&mut tx, &ctx).await?;
    set_request_context(&mut tx, &ctx).await?;
    let response = service::confirm_quote(&mut tx, &ctx, quote_id).await?;
    tx.commit().await?;
    Ok(Json(ApiOk::new(response)))
}
