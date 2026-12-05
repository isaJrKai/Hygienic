use crate::{
    app::AppState,
    cart::dto::*,
    db::rls::{enrich_user_context, set_request_context},
    error::ApiError,
    http::{extract::Authenticated, response::ApiOk},
};
use axum::{
    extract::{Path, State},
    Json,
};
use uuid::Uuid;
use validator::Validate;

pub mod dto;
pub mod repo;

pub async fn get_cart(
    State(state): State<AppState>,
    Authenticated(ctx): Authenticated,
) -> Result<Json<ApiOk<CartDto>>, ApiError> {
    let mut tx = state.pool.begin().await?;
    let ctx = enrich_user_context(&mut tx, &ctx).await?;
    set_request_context(&mut tx, &ctx).await?;
    let cart = repo::get_or_create_cart(&mut tx, &ctx).await?;
    let result = repo::cart_detail(&mut tx, cart).await?;
    tx.commit().await?;
    Ok(Json(ApiOk::new(result)))
}

pub async fn upsert_item(
    State(state): State<AppState>,
    Authenticated(ctx): Authenticated,
    Json(payload): Json<UpsertCartItemRequest>,
) -> Result<Json<ApiOk<CartDto>>, ApiError> {
    payload.validate()?;
    let mut tx = state.pool.begin().await?;
    let ctx = enrich_user_context(&mut tx, &ctx).await?;
    set_request_context(&mut tx, &ctx).await?;
    let cart = repo::get_or_create_cart(&mut tx, &ctx).await?;
    repo::upsert_item(&mut tx, cart, payload.variant_id, payload.qty).await?;
    let result = repo::cart_detail(&mut tx, cart).await?;
    tx.commit().await?;
    Ok(Json(ApiOk::new(result)))
}

pub async fn upsert_item_by_path(
    State(state): State<AppState>,
    Authenticated(ctx): Authenticated,
    Path(variant_id): Path<Uuid>,
    Json(payload): Json<UpsertCartItemByPathRequest>,
) -> Result<Json<ApiOk<CartDto>>, ApiError> {
    payload.validate()?;
    let mut tx = state.pool.begin().await?;
    let ctx = enrich_user_context(&mut tx, &ctx).await?;
    set_request_context(&mut tx, &ctx).await?;
    let cart = repo::get_or_create_cart(&mut tx, &ctx).await?;
    repo::upsert_item(&mut tx, cart, variant_id, payload.qty).await?;
    let result = repo::cart_detail(&mut tx, cart).await?;
    tx.commit().await?;
    Ok(Json(ApiOk::new(result)))
}

pub async fn delete_item(
    State(state): State<AppState>,
    Authenticated(ctx): Authenticated,
    Path(variant_id): Path<Uuid>,
) -> Result<Json<ApiOk<CartDto>>, ApiError> {
    let mut tx = state.pool.begin().await?;
    let ctx = enrich_user_context(&mut tx, &ctx).await?;
    set_request_context(&mut tx, &ctx).await?;
    let cart = repo::get_or_create_cart(&mut tx, &ctx).await?;
    repo::delete_item(&mut tx, cart, variant_id).await?;
    let result = repo::cart_detail(&mut tx, cart).await?;
    tx.commit().await?;
    Ok(Json(ApiOk::new(result)))
}

pub async fn clear_cart(
    State(state): State<AppState>,
    Authenticated(ctx): Authenticated,
) -> Result<Json<ApiOk<CartDto>>, ApiError> {
    let mut tx = state.pool.begin().await?;
    let ctx = enrich_user_context(&mut tx, &ctx).await?;
    set_request_context(&mut tx, &ctx).await?;
    let cart = repo::get_or_create_cart(&mut tx, &ctx).await?;
    repo::clear_cart(&mut tx, cart).await?;
    let result = repo::cart_detail(&mut tx, cart).await?;
    tx.commit().await?;
    Ok(Json(ApiOk::new(result)))
}
