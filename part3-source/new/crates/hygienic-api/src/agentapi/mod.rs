use axum::{
    extract::{Path, State},
    Json,
};
use uuid::Uuid;
use validator::Validate;

use crate::{
    agentapi::{dto::*, service},
    app::AppState,
    db::rls::{enrich_user_context, set_request_context},
    error::ApiError,
    http::{
        extract::{AgentAuthenticated, Authenticated},
        response::ApiOk,
    },
};

pub mod dto;
pub mod service;

pub async fn create(
    State(state): State<AppState>,
    Authenticated(ctx): Authenticated,
    Json(payload): Json<CreateAgentRequest>,
) -> Result<Json<ApiOk<AgentCreatedDto>>, ApiError> {
    payload.validate()?;
    let mut tx = state.pool.begin().await?;
    let ctx = enrich_user_context(&mut tx, &ctx).await?;
    set_request_context(&mut tx, &ctx).await?;
    let response = service::create_agent(&mut tx, &ctx, payload).await?;
    tx.commit().await?;
    Ok(Json(ApiOk::new(response)))
}

pub async fn list(
    State(state): State<AppState>,
    Authenticated(ctx): Authenticated,
) -> Result<Json<ApiOk<Vec<AgentSummaryDto>>>, ApiError> {
    let mut tx = state.pool.begin().await?;
    let ctx = enrich_user_context(&mut tx, &ctx).await?;
    set_request_context(&mut tx, &ctx).await?;
    let response = service::list_agents(&mut tx).await?;
    tx.commit().await?;
    Ok(Json(ApiOk::new(response)))
}

pub async fn revoke(
    State(state): State<AppState>,
    Authenticated(ctx): Authenticated,
    Path(agent_id): Path<Uuid>,
) -> Result<Json<ApiOk<serde_json::Value>>, ApiError> {
    let mut tx = state.pool.begin().await?;
    let ctx = enrich_user_context(&mut tx, &ctx).await?;
    set_request_context(&mut tx, &ctx).await?;
    service::revoke_agent(&mut tx, agent_id).await?;
    tx.commit().await?;
    Ok(Json(ApiOk::new(serde_json::json!({ "revoked": true }))))
}

pub async fn get_cart(
    State(state): State<AppState>,
    actor: AgentAuthenticated,
) -> Result<Json<ApiOk<crate::cart::dto::CartDto>>, ApiError> {
    actor.require_scope("cart:write")?;
    let mut tx = state.pool.begin().await?;
    set_request_context(&mut tx, &actor.ctx).await?;
    let response = service::agent_cart(&mut tx, &actor.ctx).await?;
    tx.commit().await?;
    Ok(Json(ApiOk::new(response)))
}

pub async fn upsert_item(
    State(state): State<AppState>,
    actor: AgentAuthenticated,
    Json(payload): Json<AgentCartItemRequest>,
) -> Result<Json<ApiOk<crate::cart::dto::CartDto>>, ApiError> {
    actor.require_scope("cart:write")?;
    payload.validate()?;
    let mut tx = state.pool.begin().await?;
    set_request_context(&mut tx, &actor.ctx).await?;
    let response =
        service::upsert_agent_item(&mut tx, &actor.ctx, payload).await?;
    tx.commit().await?;
    Ok(Json(ApiOk::new(response)))
}

pub async fn create_quote(
    State(state): State<AppState>,
    actor: AgentAuthenticated,
    Json(payload): Json<AgentQuoteRequest>,
) -> Result<Json<ApiOk<crate::quote::dto::CreateQuoteResponse>>, ApiError> {
    let mut tx = state.pool.begin().await?;
    set_request_context(&mut tx, &actor.ctx).await?;
    let response =
        service::create_agent_quote(&mut tx, &state.settings, &actor, payload)
            .await?;
    tx.commit().await?;
    Ok(Json(ApiOk::new(response)))
}

pub async fn checkout(
    State(state): State<AppState>,
    actor: AgentAuthenticated,
    Json(payload): Json<AgentCheckoutRequest>,
) -> Result<Json<ApiOk<crate::checkout::dto::CheckoutResponse>>, ApiError> {
    payload.validate()?;
    let mut tx = state.pool.begin().await?;
    set_request_context(&mut tx, &actor.ctx).await?;
    let response =
        service::agent_checkout(&mut tx, &state.settings, &actor, payload)
            .await?;
    tx.commit().await?;
    Ok(Json(ApiOk::new(response)))
}
