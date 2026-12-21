use axum::{
    extract::{Path, Query, State},
    Json,
};
use uuid::Uuid;

use crate::{
    app::AppState,
    appointments::dto::*,
    auth::context::RequestContext,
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
pub mod repo;

fn request_hash<T: serde::Serialize>(payload: &T) -> Result<Vec<u8>, ApiError> {
    let bytes =
        serde_json::to_vec(payload).map_err(|error| ApiError::Internal(anyhow::anyhow!(error)))?;
    Ok(idempotency::request_hash(&bytes))
}

pub async fn slots(
    State(state): State<AppState>,
    Path(offering_id): Path<Uuid>,
    Query(query): Query<SlotQuery>,
) -> Result<Json<ApiOk<Vec<SlotDto>>>, ApiError> {
    Ok(Json(ApiOk::new(
        repo::slots(&state.pool, offering_id, query).await?,
    )))
}

pub async fn list_availability(
    State(state): State<AppState>,
    Authenticated(ctx): Authenticated,
    Path(offering_id): Path<Uuid>,
) -> Result<Json<ApiOk<Vec<AvailabilityRuleDto>>>, ApiError> {
    let mut tx = state.pool.begin().await?;
    let ctx = enrich_user_context(&mut tx, &ctx).await?;
    set_request_context(&mut tx, &ctx).await?;
    let rows = repo::list_availability(&mut tx, offering_id).await?;
    tx.commit().await?;
    Ok(Json(ApiOk::new(rows)))
}

pub async fn replace_availability(
    State(state): State<AppState>,
    Authenticated(ctx): Authenticated,
    Path(offering_id): Path<Uuid>,
    Json(payload): Json<ReplaceAvailabilityRequest>,
) -> Result<Json<ApiOk<Vec<AvailabilityRuleDto>>>, ApiError> {
    let mut tx = state.pool.begin().await?;
    let ctx = enrich_user_context(&mut tx, &ctx).await?;
    set_request_context(&mut tx, &ctx).await?;
    let rows = repo::replace_availability(&mut tx, &ctx, offering_id, payload).await?;
    tx.commit().await?;
    Ok(Json(ApiOk::new(rows)))
}

pub async fn add_availability_exception(
    State(state): State<AppState>,
    Authenticated(ctx): Authenticated,
    Path(offering_id): Path<Uuid>,
    Json(payload): Json<CreateAvailabilityExceptionRequest>,
) -> Result<Json<ApiOk<CreatedAvailabilityExceptionDto>>, ApiError> {
    let mut tx = state.pool.begin().await?;
    let ctx = enrich_user_context(&mut tx, &ctx).await?;
    set_request_context(&mut tx, &ctx).await?;
    let row = repo::add_availability_exception(&mut tx, &ctx, offering_id, payload).await?;
    tx.commit().await?;
    Ok(Json(ApiOk::new(row)))
}

pub async fn create(
    State(state): State<AppState>,
    Authenticated(ctx): Authenticated,
    IdempotencyKey(key): IdempotencyKey,
    Json(payload): Json<CreateAppointmentRequest>,
) -> Result<Json<ApiOk<CreatedAppointmentDto>>, ApiError> {
    let key = key.ok_or_else(|| {
        ApiError::Validation(
            "an Idempotency-Key header is required for appointment requests".to_string(),
        )
    })?;
    let hash = request_hash(&payload)?;

    let mut tx = state.pool.begin().await?;
    let ctx = enrich_user_context(&mut tx, &ctx).await?;
    set_request_context(&mut tx, &ctx).await?;

    if let Some(saved) = idempotency::reserve(&mut tx, &ctx, &key, &hash).await? {
        let response = serde_json::from_value(saved)
            .map_err(|error| ApiError::Internal(anyhow::anyhow!(error)))?;
        tx.commit().await?;
        return Ok(Json(ApiOk::new(response)));
    }

    let response =
        repo::create_appointment(&mut tx, payload.offering_id, payload.scheduled_start).await?;

    idempotency::store_response(
        &mut tx,
        &ctx,
        &key,
        200,
        &serde_json::to_value(&response)
            .map_err(|error| ApiError::Internal(anyhow::anyhow!(error)))?,
    )
    .await?;

    tx.commit().await?;
    Ok(Json(ApiOk::new(response)))
}

pub async fn reschedule(
    State(state): State<AppState>,
    Authenticated(ctx): Authenticated,
    IdempotencyKey(key): IdempotencyKey,
    Path(reservation_id): Path<Uuid>,
    Json(payload): Json<RescheduleAppointmentRequest>,
) -> Result<Json<ApiOk<CreatedAppointmentDto>>, ApiError> {
    let key = key.ok_or_else(|| {
        ApiError::Validation("an Idempotency-Key header is required for rescheduling".to_string())
    })?;
    let hash = request_hash(&(reservation_id, &payload))?;

    let mut tx = state.pool.begin().await?;
    let ctx = enrich_user_context(&mut tx, &ctx).await?;
    set_request_context(&mut tx, &ctx).await?;

    if let Some(saved) = idempotency::reserve(&mut tx, &ctx, &key, &hash).await? {
        let response = serde_json::from_value(saved)
            .map_err(|error| ApiError::Internal(anyhow::anyhow!(error)))?;
        tx.commit().await?;
        return Ok(Json(ApiOk::new(response)));
    }

    let response = repo::reschedule_appointment(
        &mut tx,
        reservation_id,
        payload.scheduled_start,
        payload.expected_version,
    )
    .await?;

    idempotency::store_response(
        &mut tx,
        &ctx,
        &key,
        200,
        &serde_json::to_value(&response)
            .map_err(|error| ApiError::Internal(anyhow::anyhow!(error)))?,
    )
    .await?;

    tx.commit().await?;
    Ok(Json(ApiOk::new(response)))
}

pub async fn list_mine(
    State(state): State<AppState>,
    Authenticated(ctx): Authenticated,
) -> Result<Json<ApiOk<Vec<ServiceAppointmentDto>>>, ApiError> {
    let mut tx = state.pool.begin().await?;
    let ctx = enrich_user_context(&mut tx, &ctx).await?;
    set_request_context(&mut tx, &ctx).await?;
    let rows = repo::list_my_appointments(&mut tx, &ctx).await?;
    tx.commit().await?;
    Ok(Json(ApiOk::new(rows)))
}

pub async fn list_provider(
    State(state): State<AppState>,
    Authenticated(ctx): Authenticated,
    Path(provider_id): Path<Uuid>,
) -> Result<Json<ApiOk<Vec<ServiceAppointmentDto>>>, ApiError> {
    let mut tx = state.pool.begin().await?;
    let ctx = enrich_user_context(&mut tx, &ctx).await?;
    set_request_context(&mut tx, &ctx).await?;
    let rows = repo::list_provider_appointments(&mut tx, provider_id).await?;
    tx.commit().await?;
    Ok(Json(ApiOk::new(rows)))
}

pub async fn update_status(
    State(state): State<AppState>,
    Authenticated(ctx): Authenticated,
    Path(reservation_id): Path<Uuid>,
    Json(payload): Json<AppointmentStatusRequest>,
) -> Result<Json<ApiOk<serde_json::Value>>, ApiError> {
    let mut tx = state.pool.begin().await?;
    let ctx: RequestContext = enrich_user_context(&mut tx, &ctx).await?;
    set_request_context(&mut tx, &ctx).await?;
    repo::update_status(&mut tx, reservation_id, payload).await?;
    tx.commit().await?;
    Ok(Json(ApiOk::new(serde_json::json!({ "updated": true }))))
}
