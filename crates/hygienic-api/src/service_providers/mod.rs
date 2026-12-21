use axum::{
    extract::{Path, Query, State},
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
    service_providers::dto::*,
};

pub mod dto;
pub mod repo;

pub async fn create_provider(
    State(state): State<AppState>,
    Authenticated(ctx): Authenticated,
    Json(payload): Json<CreateServiceProviderRequest>,
) -> Result<Json<ApiOk<ServiceProviderDto>>, ApiError> {
    payload.validate()?;
    let mut tx = state.pool.begin().await?;
    let ctx = enrich_user_context(&mut tx, &ctx).await?;
    set_request_context(&mut tx, &ctx).await?;
    let provider = repo::create_provider(&mut tx, &ctx, payload).await?;
    tx.commit().await?;
    Ok(Json(ApiOk::new(provider)))
}

pub async fn create_workspace(
    State(state): State<AppState>,
    Authenticated(ctx): Authenticated,
    IdempotencyKey(key): IdempotencyKey,
    Json(payload): Json<CreateServiceProviderWorkspaceRequest>,
) -> Result<Json<ApiOk<ServiceProviderProfileDto>>, ApiError> {
    payload.validate()?;
    if payload.availability.is_empty() {
        return Err(ApiError::Validation(
            "add at least one weekly availability window before submitting".to_string(),
        ));
    }
    let key = key.ok_or_else(|| {
        ApiError::Validation("an Idempotency-Key header is required for provider setup".to_string())
    })?;
    let bytes =
        serde_json::to_vec(&payload).map_err(|error| ApiError::Internal(anyhow::anyhow!(error)))?;
    let hash = idempotency::request_hash(&bytes);

    let mut tx = state.pool.begin().await?;
    let ctx = enrich_user_context(&mut tx, &ctx).await?;
    set_request_context(&mut tx, &ctx).await?;

    if let Some(saved) = idempotency::reserve(&mut tx, &ctx, &key, &hash).await? {
        let response = serde_json::from_value(saved)
            .map_err(|error| ApiError::Internal(anyhow::anyhow!(error)))?;
        tx.commit().await?;
        return Ok(Json(ApiOk::new(response)));
    }

    let provider = repo::create_provider(&mut tx, &ctx, payload.provider).await?;
    let location = repo::create_location(&mut tx, &ctx, provider.id, payload.location).await?;
    let mut offering_request = payload.offering;
    offering_request.location_id = Some(location.id);
    let offering = repo::create_offering(&mut tx, &ctx, provider.id, offering_request).await?;

    crate::appointments::repo::replace_availability(
        &mut tx,
        &ctx,
        offering.id,
        crate::appointments::dto::ReplaceAvailabilityRequest {
            member_user_id: None,
            rules: payload.availability,
        },
    )
    .await?;

    let response = ServiceProviderProfileDto {
        provider,
        locations: vec![location],
        offerings: vec![offering],
    };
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

pub async fn my_providers(
    State(state): State<AppState>,
    Authenticated(ctx): Authenticated,
) -> Result<Json<ApiOk<Vec<MyServiceProviderDto>>>, ApiError> {
    let mut tx = state.pool.begin().await?;
    let ctx = enrich_user_context(&mut tx, &ctx).await?;
    set_request_context(&mut tx, &ctx).await?;
    let providers = repo::list_my_providers(&mut tx, &ctx).await?;
    tx.commit().await?;
    Ok(Json(ApiOk::new(providers)))
}

pub async fn workspace_profile(
    State(state): State<AppState>,
    Authenticated(ctx): Authenticated,
    Path(provider_id): Path<Uuid>,
) -> Result<Json<ApiOk<ServiceProviderProfileDto>>, ApiError> {
    let mut tx = state.pool.begin().await?;
    let ctx = enrich_user_context(&mut tx, &ctx).await?;
    set_request_context(&mut tx, &ctx).await?;
    let profile = repo::get_workspace_profile(&mut tx, provider_id)
        .await?
        .ok_or(ApiError::NotFound)?;
    tx.commit().await?;
    Ok(Json(ApiOk::new(profile)))
}

pub async fn public_profile(
    State(state): State<AppState>,
    Path(slug): Path<String>,
) -> Result<Json<ApiOk<ServiceProviderProfileDto>>, ApiError> {
    let profile = repo::get_public_profile(&state.pool, &slug)
        .await?
        .ok_or(ApiError::NotFound)?;
    Ok(Json(ApiOk::new(profile)))
}

pub async fn update_provider(
    State(state): State<AppState>,
    Authenticated(ctx): Authenticated,
    Path(provider_id): Path<Uuid>,
    Json(payload): Json<UpdateServiceProviderRequest>,
) -> Result<Json<ApiOk<ServiceProviderDto>>, ApiError> {
    payload.validate()?;
    let mut tx = state.pool.begin().await?;
    let ctx = enrich_user_context(&mut tx, &ctx).await?;
    set_request_context(&mut tx, &ctx).await?;
    let provider = repo::update_provider(&mut tx, provider_id, payload).await?;
    tx.commit().await?;
    Ok(Json(ApiOk::new(provider)))
}

pub async fn create_location(
    State(state): State<AppState>,
    Authenticated(ctx): Authenticated,
    Path(provider_id): Path<Uuid>,
    Json(payload): Json<CreateServiceProviderLocationRequest>,
) -> Result<Json<ApiOk<ServiceProviderLocationDto>>, ApiError> {
    payload.validate()?;
    let mut tx = state.pool.begin().await?;
    let ctx = enrich_user_context(&mut tx, &ctx).await?;
    set_request_context(&mut tx, &ctx).await?;
    let location = repo::create_location(&mut tx, &ctx, provider_id, payload).await?;
    tx.commit().await?;
    Ok(Json(ApiOk::new(location)))
}

pub async fn create_offering(
    State(state): State<AppState>,
    Authenticated(ctx): Authenticated,
    Path(provider_id): Path<Uuid>,
    Json(payload): Json<CreateServiceOfferingRequest>,
) -> Result<Json<ApiOk<ServiceOfferingDto>>, ApiError> {
    payload.validate()?;
    let mut tx = state.pool.begin().await?;
    let ctx = enrich_user_context(&mut tx, &ctx).await?;
    set_request_context(&mut tx, &ctx).await?;
    let offering = repo::create_offering(&mut tx, &ctx, provider_id, payload).await?;
    tx.commit().await?;
    Ok(Json(ApiOk::new(offering)))
}

pub async fn update_offering(
    State(state): State<AppState>,
    Authenticated(ctx): Authenticated,
    Path(offering_id): Path<Uuid>,
    Json(payload): Json<UpdateServiceOfferingRequest>,
) -> Result<Json<ApiOk<ServiceOfferingDto>>, ApiError> {
    payload.validate()?;
    let mut tx = state.pool.begin().await?;
    let ctx = enrich_user_context(&mut tx, &ctx).await?;
    set_request_context(&mut tx, &ctx).await?;
    let offering = repo::update_offering(&mut tx, offering_id, payload).await?;
    tx.commit().await?;
    Ok(Json(ApiOk::new(offering)))
}

pub async fn public_offerings(
    State(state): State<AppState>,
    Query(query): Query<ServiceOfferingSearchQuery>,
) -> Result<Json<ApiOk<Vec<PublicServiceOfferingDto>>>, ApiError> {
    let offerings = repo::list_public_service_offerings(&state.pool, query).await?;
    Ok(Json(ApiOk::new(offerings)))
}

pub async fn public_offering(
    State(state): State<AppState>,
    Path(offering_id): Path<Uuid>,
) -> Result<Json<ApiOk<PublicServiceOfferingDto>>, ApiError> {
    let offering = repo::get_public_service_offering(&state.pool, offering_id)
        .await?
        .ok_or(ApiError::NotFound)?;
    Ok(Json(ApiOk::new(offering)))
}
