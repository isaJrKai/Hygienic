use axum::{
    extract::{Path, State},
    Json,
};
use uuid::Uuid;
use validator::Validate;

use crate::{
    admin::dto::*,
    app::AppState,
    db::rls::{enrich_user_context, resolve_admin_actor},
    error::ApiError,
    http::{extract::Authenticated, response::ApiOk},
};

pub mod dto;
pub mod repo;

pub async fn moderate_vendor(
    State(state): State<AppState>,
    Authenticated(ctx): Authenticated,
    Path(vendor_id): Path<Uuid>,
    Json(payload): Json<ModerationRequest>,
) -> Result<Json<ApiOk<serde_json::Value>>, ApiError> {
    payload.validate()?;
    let mut tx = state.pool.begin().await?;
    let ctx = enrich_user_context(&mut tx, &ctx).await?;
    let actor = resolve_admin_actor(&mut tx, &ctx).await?;
    repo::moderate_vendor(&mut tx, &actor, vendor_id, payload).await?;
    tx.commit().await?;
    Ok(Json(ApiOk::new(serde_json::json!({ "updated": true }))))
}

pub async fn moderate_specialist(
    State(state): State<AppState>,
    Authenticated(ctx): Authenticated,
    Path(specialist_id): Path<Uuid>,
    Json(payload): Json<ModerationRequest>,
) -> Result<Json<ApiOk<serde_json::Value>>, ApiError> {
    payload.validate()?;
    let mut tx = state.pool.begin().await?;
    let ctx = enrich_user_context(&mut tx, &ctx).await?;
    let actor = resolve_admin_actor(&mut tx, &ctx).await?;
    repo::moderate_specialist(&mut tx, &actor, specialist_id, payload).await?;
    tx.commit().await?;
    Ok(Json(ApiOk::new(serde_json::json!({ "updated": true }))))
}

pub async fn set_specialist_categories(
    State(state): State<AppState>,
    Authenticated(ctx): Authenticated,
    Path(specialist_id): Path<Uuid>,
    Json(payload): Json<SpecialistCategoryAssignmentRequest>,
) -> Result<Json<ApiOk<serde_json::Value>>, ApiError> {
    payload.validate()?;
    let mut tx = state.pool.begin().await?;
    let ctx = enrich_user_context(&mut tx, &ctx).await?;
    let actor = resolve_admin_actor(&mut tx, &ctx).await?;
    repo::set_specialist_categories(&mut tx, &actor, specialist_id, payload).await?;
    tx.commit().await?;
    Ok(Json(ApiOk::new(serde_json::json!({ "updated": true }))))
}

pub async fn moderate_product(
    State(state): State<AppState>,
    Authenticated(ctx): Authenticated,
    Path(product_id): Path<Uuid>,
    Json(payload): Json<ModerationRequest>,
) -> Result<Json<ApiOk<serde_json::Value>>, ApiError> {
    payload.validate()?;
    let mut tx = state.pool.begin().await?;
    let ctx = enrich_user_context(&mut tx, &ctx).await?;
    resolve_admin_actor(&mut tx, &ctx).await?;
    repo::moderate_product(&mut tx, product_id, payload).await?;
    tx.commit().await?;
    Ok(Json(ApiOk::new(serde_json::json!({ "updated": true }))))
}

pub async fn read_sensitive_messages(
    State(state): State<AppState>,
    Authenticated(ctx): Authenticated,
    Path(booking_id): Path<Uuid>,
    Json(payload): Json<SensitiveAccessRequest>,
) -> Result<Json<ApiOk<Vec<crate::consultations::dto::MessageDto>>>, ApiError> {
    payload.validate()?;
    let mut tx = state.pool.begin().await?;
    let ctx = enrich_user_context(&mut tx, &ctx).await?;
    resolve_admin_actor(&mut tx, &ctx).await?;
    let rows =
        repo::read_sensitive_messages(&mut tx, &state.cipher, booking_id, payload.reason).await?;
    tx.commit().await?;
    Ok(Json(ApiOk::new(rows)))
}

pub async fn decide_payout_destination(
    State(state): State<AppState>,
    Authenticated(ctx): Authenticated,
    Path(change_id): Path<i64>,
    Json(payload): Json<PayoutDecisionRequest>,
) -> Result<Json<ApiOk<serde_json::Value>>, ApiError> {
    payload.validate()?;
    let mut tx = state.pool.begin().await?;
    let ctx = enrich_user_context(&mut tx, &ctx).await?;
    let actor = resolve_admin_actor(&mut tx, &ctx).await?;
    repo::decide_payout_destination(&mut tx, &actor, change_id, payload).await?;
    tx.commit().await?;
    Ok(Json(ApiOk::new(serde_json::json!({ "updated": true }))))
}
