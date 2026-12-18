use axum::{
    extract::{Path, Query, State},
    Json,
};
use uuid::Uuid;
use validator::Validate;

use crate::{
    app::AppState,
    consultations::dto::*,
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

pub mod dto;
pub mod service;

pub async fn search(
    State(state): State<AppState>,
    Query(query): Query<SpecialistSearch>,
) -> Result<Json<ApiOk<Vec<PublicSpecialistDto>>>, ApiError> {
    Ok(Json(ApiOk::new(
        service::search_specialists(&state.pool, query).await?,
    )))
}

pub async fn list_specialist_categories(
    State(state): State<AppState>,
    Path(specialist_id): Path<Uuid>,
) -> Result<Json<ApiOk<Vec<SpecialistCategoryDto>>>, ApiError> {
    Ok(Json(ApiOk::new(
        service::list_specialist_categories(&state.pool, specialist_id).await?,
    )))
}

pub async fn slots(
    State(state): State<AppState>,
    Path(specialist_id): Path<Uuid>,
    Query(query): Query<SlotQuery>,
) -> Result<Json<ApiOk<Vec<SlotDto>>>, ApiError> {
    Ok(Json(ApiOk::new(
        service::slots(&state.pool, specialist_id, query).await?,
    )))
}

pub async fn create_booking(
    State(state): State<AppState>,
    Authenticated(ctx): Authenticated,
    IdempotencyKey(key): IdempotencyKey,
    Json(payload): Json<CreateBookingRequest>,
) -> Result<Json<ApiOk<BookingCreatedDto>>, ApiError> {
    payload.validate()?;
    let hash = idempotency::request_hash(&serde_json::to_vec(&payload).unwrap_or_default());

    let mut tx = state.pool.begin().await?;
    let ctx = enrich_user_context(&mut tx, &ctx).await?;
    set_request_context(&mut tx, &ctx).await?;

    if let Some(key) = &key {
        if let Some(saved) = idempotency::reserve(&mut tx, &ctx, key, &hash).await? {
            let response = serde_json::from_value(saved)
                .map_err(|error| ApiError::Internal(anyhow::anyhow!(error)))?;
            tx.commit().await?;
            return Ok(Json(ApiOk::new(response)));
        }
    }

    let response = service::create_booking(&mut tx, &state.cipher, &ctx, payload).await?;

    if let Some(key) = &key {
        idempotency::store_response(
            &mut tx,
            &ctx,
            key,
            200,
            &serde_json::to_value(&response)
                .map_err(|error| ApiError::Internal(anyhow::anyhow!(error)))?,
        )
        .await?;
    }

    tx.commit().await?;
    Ok(Json(ApiOk::new(response)))
}

pub async fn list_bookings(
    State(state): State<AppState>,
    Authenticated(ctx): Authenticated,
) -> Result<Json<ApiOk<Vec<BookingDto>>>, ApiError> {
    let mut tx = state.pool.begin().await?;
    let ctx = enrich_user_context(&mut tx, &ctx).await?;
    set_request_context(&mut tx, &ctx).await?;
    let rows = service::list_bookings(&mut tx).await?;
    tx.commit().await?;
    Ok(Json(ApiOk::new(rows)))
}

pub async fn send_message(
    State(state): State<AppState>,
    Authenticated(ctx): Authenticated,
    Path(booking_id): Path<Uuid>,
    Json(payload): Json<SendMessageRequest>,
) -> Result<Json<ApiOk<MessageDto>>, ApiError> {
    payload.validate()?;
    let mut tx = state.pool.begin().await?;
    let ctx = enrich_user_context(&mut tx, &ctx).await?;
    set_request_context(&mut tx, &ctx).await?;
    let message = service::send_message(&mut tx, &state.cipher, &ctx, booking_id, payload).await?;
    tx.commit().await?;
    Ok(Json(ApiOk::new(message)))
}

pub async fn list_messages(
    State(state): State<AppState>,
    Authenticated(ctx): Authenticated,
    Path(booking_id): Path<Uuid>,
) -> Result<Json<ApiOk<Vec<MessageDto>>>, ApiError> {
    let mut tx = state.pool.begin().await?;
    let ctx = enrich_user_context(&mut tx, &ctx).await?;
    set_request_context(&mut tx, &ctx).await?;
    let messages = service::list_messages(&mut tx, &state.cipher, booking_id).await?;
    tx.commit().await?;
    Ok(Json(ApiOk::new(messages)))
}

pub async fn change_status(
    State(state): State<AppState>,
    Authenticated(ctx): Authenticated,
    Path(booking_id): Path<Uuid>,
    Json(payload): Json<BookingStatusRequest>,
) -> Result<Json<ApiOk<serde_json::Value>>, ApiError> {
    let mut tx = state.pool.begin().await?;
    let ctx = enrich_user_context(&mut tx, &ctx).await?;
    set_request_context(&mut tx, &ctx).await?;
    service::change_status(&mut tx, &state.cipher, &ctx, booking_id, payload).await?;
    tx.commit().await?;
    Ok(Json(ApiOk::new(serde_json::json!({ "updated": true }))))
}

pub async fn review(
    State(state): State<AppState>,
    Authenticated(ctx): Authenticated,
    Path(booking_id): Path<Uuid>,
    Json(payload): Json<ConsultReviewRequest>,
) -> Result<Json<ApiOk<serde_json::Value>>, ApiError> {
    payload.validate()?;
    let mut tx = state.pool.begin().await?;
    let ctx = enrich_user_context(&mut tx, &ctx).await?;
    set_request_context(&mut tx, &ctx).await?;
    let id = service::review(&mut tx, &ctx, booking_id, payload).await?;
    tx.commit().await?;
    Ok(Json(ApiOk::new(serde_json::json!({ "id": id }))))
}

pub async fn list_services(
    State(state): State<AppState>,
    Path(specialist_id): Path<Uuid>,
) -> Result<Json<ApiOk<Vec<PublicServiceDto>>>, ApiError> {
    Ok(Json(ApiOk::new(
        service::list_public_services(&state.pool, specialist_id).await?,
    )))
}
