use crate::{app::AppState, catalogue::dto::*, error::ApiError, http::response::ApiOk};
use axum::{
    extract::{Path, Query, State},
    Json,
};
use uuid::Uuid;

pub mod dto;
pub mod repo;

pub async fn list_domains(
    State(state): State<AppState>,
) -> Result<Json<ApiOk<Vec<DomainDto>>>, ApiError> {
    Ok(Json(ApiOk::new(repo::list_domains(&state.pool).await?)))
}
pub async fn list_categories(
    State(state): State<AppState>,
    Query(query): Query<CategoryQuery>,
) -> Result<Json<ApiOk<Vec<CategoryDto>>>, ApiError> {
    Ok(Json(ApiOk::new(
        repo::list_categories(&state.pool, query).await?,
    )))
}
pub async fn search_products(
    State(state): State<AppState>,
    Query(query): Query<ProductSearchQuery>,
) -> Result<Json<ApiOk<ProductSearchResponse>>, ApiError> {
    Ok(Json(ApiOk::new(
        repo::search_products(&state.pool, query.normalised()).await?,
    )))
}
pub async fn product_detail(
    State(state): State<AppState>,
    Path(product_id): Path<Uuid>,
) -> Result<Json<ApiOk<ProductDetailDto>>, ApiError> {
    let item = repo::product_detail(&state.pool, product_id)
        .await?
        .ok_or(ApiError::NotFound)?;
    Ok(Json(ApiOk::new(item)))
}
