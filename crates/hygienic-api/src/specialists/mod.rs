use axum::{
    extract::{Path, State},
    Json,
};
use uuid::Uuid;
use validator::Validate;

use crate::{
    app::AppState,
    db::rls::{enrich_user_context, resolve_specialist_actor, set_request_context},
    error::ApiError,
    http::{extract::Authenticated, response::ApiOk},
    specialists::dto::*,
};

pub mod dto;
pub mod repo;

pub async fn apply(
    State(state): State<AppState>,
    Authenticated(ctx): Authenticated,
    Json(payload): Json<ApplyAsSpecialistRequest>,
) -> Result<Json<ApiOk<SpecialistDto>>, ApiError> {
    payload.validate()?;
    let mut tx = state.pool.begin().await?;
    let ctx = enrich_user_context(&mut tx, &ctx).await?;
    set_request_context(&mut tx, &ctx).await?;
    let specialist = repo::apply(&mut tx, &ctx, payload).await?;
    tx.commit().await?;
    Ok(Json(ApiOk::new(specialist)))
}

pub async fn dashboard(
    State(state): State<AppState>,
    Authenticated(ctx): Authenticated,
) -> Result<Json<ApiOk<SpecialistDashboardDto>>, ApiError> {
    let mut tx = state.pool.begin().await?;
    let ctx = enrich_user_context(&mut tx, &ctx).await?;
    let actor = resolve_specialist_actor(&mut tx, &ctx).await?;
    let dashboard = repo::dashboard(&mut tx, actor.specialist_id).await?;
    tx.commit().await?;
    Ok(Json(ApiOk::new(dashboard)))
}

pub async fn update_profile(
    State(state): State<AppState>,
    Authenticated(ctx): Authenticated,
    Json(payload): Json<UpdateSpecialistRequest>,
) -> Result<Json<ApiOk<SpecialistDto>>, ApiError> {
    payload.validate()?;
    let mut tx = state.pool.begin().await?;
    let ctx = enrich_user_context(&mut tx, &ctx).await?;
    let actor = resolve_specialist_actor(&mut tx, &ctx).await?;
    let specialist = repo::update_profile(&mut tx, actor.specialist_id, payload).await?;
    tx.commit().await?;
    Ok(Json(ApiOk::new(specialist)))
}

pub async fn create_service(
    State(state): State<AppState>,
    Authenticated(ctx): Authenticated,
    Json(payload): Json<UpsertServiceRequest>,
) -> Result<Json<ApiOk<ServiceDto>>, ApiError> {
    payload.validate()?;
    let mut tx = state.pool.begin().await?;
    let ctx = enrich_user_context(&mut tx, &ctx).await?;
    let actor = resolve_specialist_actor(&mut tx, &ctx).await?;
    let service = repo::upsert_service(&mut tx, actor.specialist_id, None, payload).await?;
    tx.commit().await?;
    Ok(Json(ApiOk::new(service)))
}

pub async fn update_service(
    State(state): State<AppState>,
    Authenticated(ctx): Authenticated,
    Path(service_id): Path<Uuid>,
    Json(payload): Json<UpsertServiceRequest>,
) -> Result<Json<ApiOk<ServiceDto>>, ApiError> {
    payload.validate()?;
    let mut tx = state.pool.begin().await?;
    let ctx = enrich_user_context(&mut tx, &ctx).await?;
    let actor = resolve_specialist_actor(&mut tx, &ctx).await?;
    let service =
        repo::upsert_service(&mut tx, actor.specialist_id, Some(service_id), payload).await?;
    tx.commit().await?;
    Ok(Json(ApiOk::new(service)))
}

pub async fn list_availability(
    State(state): State<AppState>,
    Authenticated(ctx): Authenticated,
) -> Result<Json<ApiOk<Vec<AvailabilityRuleDto>>>, ApiError> {
    let mut tx = state.pool.begin().await?;
    let ctx = enrich_user_context(&mut tx, &ctx).await?;
    let actor = resolve_specialist_actor(&mut tx, &ctx).await?;
    let rows = repo::list_availability(&mut tx, actor.specialist_id).await?;
    tx.commit().await?;
    Ok(Json(ApiOk::new(rows)))
}

pub async fn replace_availability(
    State(state): State<AppState>,
    Authenticated(ctx): Authenticated,
    Json(rules): Json<Vec<AvailabilityRuleRequest>>,
) -> Result<Json<ApiOk<Vec<AvailabilityRuleDto>>>, ApiError> {
    for rule in &rules {
        rule.validate()?;
    }
    let mut tx = state.pool.begin().await?;
    let ctx = enrich_user_context(&mut tx, &ctx).await?;
    let actor = resolve_specialist_actor(&mut tx, &ctx).await?;
    let rows = repo::replace_availability(&mut tx, actor.specialist_id, rules).await?;
    tx.commit().await?;
    Ok(Json(ApiOk::new(rows)))
}

pub async fn add_exception(
    State(state): State<AppState>,
    Authenticated(ctx): Authenticated,
    Json(payload): Json<AvailabilityExceptionRequest>,
) -> Result<Json<ApiOk<serde_json::Value>>, ApiError> {
    payload.validate()?;
    let mut tx = state.pool.begin().await?;
    let ctx = enrich_user_context(&mut tx, &ctx).await?;
    let actor = resolve_specialist_actor(&mut tx, &ctx).await?;
    let id = repo::add_exception(&mut tx, actor.specialist_id, payload).await?;
    tx.commit().await?;
    Ok(Json(ApiOk::new(serde_json::json!({ "id": id }))))
}

pub async fn complete_consultation(
    State(state): State<AppState>,
    Authenticated(ctx): Authenticated,
    Path(booking_id): Path<Uuid>,
    Json(input): Json<CompleteConsultEnvelope>,
) -> Result<Json<ApiOk<serde_json::Value>>, ApiError> {
    input.outcome.validate()?;
    let mut tx = state.pool.begin().await?;
    let ctx = enrich_user_context(&mut tx, &ctx).await?;
    let actor = resolve_specialist_actor(&mut tx, &ctx).await?;

    repo::complete_consultation(
        &mut tx,
        &state.cipher,
        &actor.ctx,
        actor.specialist_id,
        booking_id,
        input.expected_version,
        input.outcome,
    )
    .await?;

    tx.commit().await?;
    Ok(Json(ApiOk::new(
        serde_json::json!({ "status": "completed" }),
    )))
}

#[derive(Debug, serde::Deserialize)]
pub struct CompleteConsultEnvelope {
    pub expected_version: i32,
    #[serde(flatten)]
    pub outcome: CompleteConsultRequest,
}
