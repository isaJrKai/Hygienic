use axum::{
    extract::{Path, Query, State},
    Json,
};
use uuid::Uuid;

use crate::{
    app::AppState,
    db::rls::{enrich_user_context, set_request_context},
    error::ApiError,
    http::{extract::Authenticated, response::ApiOk},
    orders::dto::*,
    pagination::{Page, PageQuery},
};

pub mod dto;
pub mod repo;

pub async fn list_orders(
    State(state): State<AppState>,
    Authenticated(ctx): Authenticated,
    Query(query): Query<PageQuery>,
) -> Result<Json<ApiOk<Page<OrderSummaryDto>>>, ApiError> {
    let query = query.normalised();
    let mut tx = state.pool.begin().await?;
    let ctx = enrich_user_context(&mut tx, &ctx).await?;
    set_request_context(&mut tx, &ctx).await?;
    let items = repo::list_orders(&mut tx, query.limit, query.offset).await?;
    tx.commit().await?;
    Ok(Json(ApiOk::new(Page {
        items,
        limit: query.limit,
        offset: query.offset,
    })))
}

pub async fn get_order(
    State(state): State<AppState>,
    Authenticated(ctx): Authenticated,
    Path(order_id): Path<Uuid>,
) -> Result<Json<ApiOk<OrderDetailDto>>, ApiError> {
    let mut tx = state.pool.begin().await?;
    let ctx = enrich_user_context(&mut tx, &ctx).await?;
    set_request_context(&mut tx, &ctx).await?;
    let order = repo::get_order(&mut tx, order_id)
        .await?
        .ok_or(ApiError::NotFound)?;
    tx.commit().await?;
    Ok(Json(ApiOk::new(order)))
}
