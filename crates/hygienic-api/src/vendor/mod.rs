use axum::{
    extract::{Path, Query, State},
    Json,
};
use serde::Deserialize;
use uuid::Uuid;
use validator::Validate;

use crate::{
    app::AppState,
    db::rls::{enrich_user_context, resolve_vendor_actor},
    error::ApiError,
    http::{
        extract::{Authenticated, VendorSelection},
        response::ApiOk,
    },
    pagination::PageQuery,
    vendor::{dto::*, orders as vendor_orders},
};

pub mod dto;
pub mod orders;
pub mod repo;

#[derive(Debug, Deserialize)]
pub struct OrderFilter {
    pub status: Option<String>,
    #[serde(flatten)]
    pub page: PageQuery,
}

macro_rules! vendor_tx {
    ($state:expr, $ctx:expr, $sel:expr) => {{
        let mut tx = $state.pool.begin().await?;
        let ctx = enrich_user_context(&mut tx, &$ctx).await?;
        let actor = resolve_vendor_actor(&mut tx, &ctx, $sel).await?;
        (tx, actor)
    }};
}

pub async fn register_vendor(
    State(state): State<AppState>,
    Authenticated(ctx): Authenticated,
    Json(payload): Json<CreateVendorRequest>,
) -> Result<Json<ApiOk<VendorDto>>, ApiError> {
    payload.validate()?;

    let mut tx = state.pool.begin().await?;
    let ctx = enrich_user_context(&mut tx, &ctx).await?;
    crate::db::rls::set_request_context(&mut tx, &ctx).await?;

    let vendor = repo::create_vendor(&mut tx, &ctx, payload).await?;
    tx.commit().await?;

    Ok(Json(ApiOk::new(vendor)))
}

pub async fn my_vendor(
    State(state): State<AppState>,
    Authenticated(ctx): Authenticated,
    VendorSelection(selected): VendorSelection,
) -> Result<Json<ApiOk<VendorDashboardDto>>, ApiError> {
    let (mut tx, actor) = vendor_tx!(state, ctx, selected);
    let dashboard = repo::dashboard(&mut tx, actor.vendor_id).await?;
    tx.commit().await?;
    Ok(Json(ApiOk::new(dashboard)))
}

pub async fn update_vendor(
    State(state): State<AppState>,
    Authenticated(ctx): Authenticated,
    VendorSelection(selected): VendorSelection,
    Json(payload): Json<UpdateVendorRequest>,
) -> Result<Json<ApiOk<VendorDto>>, ApiError> {
    payload.validate()?;
    let (mut tx, actor) = vendor_tx!(state, ctx, selected);
    let vendor = repo::update_vendor(&mut tx, actor.vendor_id, payload).await?;
    tx.commit().await?;
    Ok(Json(ApiOk::new(vendor)))
}

pub async fn create_product(
    State(state): State<AppState>,
    Authenticated(ctx): Authenticated,
    VendorSelection(selected): VendorSelection,
    Json(payload): Json<UpsertProductRequest>,
) -> Result<Json<ApiOk<ProductAdminDto>>, ApiError> {
    payload.validate()?;
    let (mut tx, actor) = vendor_tx!(state, ctx, selected);
    let product = repo::create_product(&mut tx, actor.vendor_id, payload).await?;
    tx.commit().await?;
    Ok(Json(ApiOk::new(product)))
}

pub async fn update_product(
    State(state): State<AppState>,
    Authenticated(ctx): Authenticated,
    VendorSelection(selected): VendorSelection,
    Path(product_id): Path<Uuid>,
    Json(payload): Json<UpsertProductRequest>,
) -> Result<Json<ApiOk<ProductAdminDto>>, ApiError> {
    payload.validate()?;
    let (mut tx, actor) = vendor_tx!(state, ctx, selected);
    let product = repo::update_product(&mut tx, actor.vendor_id, product_id, payload).await?;
    tx.commit().await?;
    Ok(Json(ApiOk::new(product)))
}

pub async fn set_product_status(
    State(state): State<AppState>,
    Authenticated(ctx): Authenticated,
    VendorSelection(selected): VendorSelection,
    Path(product_id): Path<Uuid>,
    Json(payload): Json<PublishProductRequest>,
) -> Result<Json<ApiOk<ProductAdminDto>>, ApiError> {
    let (mut tx, actor) = vendor_tx!(state, ctx, selected);
    let product =
        repo::set_product_status(&mut tx, actor.vendor_id, product_id, &payload.status).await?;
    tx.commit().await?;
    Ok(Json(ApiOk::new(product)))
}

pub async fn create_variant(
    State(state): State<AppState>,
    Authenticated(ctx): Authenticated,
    VendorSelection(selected): VendorSelection,
    Path(product_id): Path<Uuid>,
    Json(payload): Json<UpsertVariantRequest>,
) -> Result<Json<ApiOk<VariantAdminDto>>, ApiError> {
    payload.validate()?;
    let (mut tx, actor) = vendor_tx!(state, ctx, selected);
    let variant = repo::upsert_variant(&mut tx, actor.vendor_id, product_id, None, payload).await?;
    tx.commit().await?;
    Ok(Json(ApiOk::new(variant)))
}

pub async fn update_variant(
    State(state): State<AppState>,
    Authenticated(ctx): Authenticated,
    VendorSelection(selected): VendorSelection,
    Path((product_id, variant_id)): Path<(Uuid, Uuid)>,
    Json(payload): Json<UpsertVariantRequest>,
) -> Result<Json<ApiOk<VariantAdminDto>>, ApiError> {
    payload.validate()?;
    let (mut tx, actor) = vendor_tx!(state, ctx, selected);
    let variant = repo::upsert_variant(
        &mut tx,
        actor.vendor_id,
        product_id,
        Some(variant_id),
        payload,
    )
    .await?;
    tx.commit().await?;
    Ok(Json(ApiOk::new(variant)))
}

pub async fn adjust_stock(
    State(state): State<AppState>,
    Authenticated(ctx): Authenticated,
    VendorSelection(selected): VendorSelection,
    Path(variant_id): Path<Uuid>,
    Json(payload): Json<AdjustStockRequest>,
) -> Result<Json<ApiOk<VariantAdminDto>>, ApiError> {
    payload.validate()?;
    let (mut tx, actor) = vendor_tx!(state, ctx, selected);
    let variant =
        repo::adjust_stock(&mut tx, &actor.ctx, actor.vendor_id, variant_id, payload).await?;
    tx.commit().await?;
    Ok(Json(ApiOk::new(variant)))
}

pub async fn register_image(
    State(state): State<AppState>,
    Authenticated(ctx): Authenticated,
    VendorSelection(selected): VendorSelection,
    Path(product_id): Path<Uuid>,
    Json(payload): Json<RegisterImageRequest>,
) -> Result<Json<ApiOk<serde_json::Value>>, ApiError> {
    payload.validate()?;
    let (mut tx, actor) = vendor_tx!(state, ctx, selected);
    repo::register_image(&mut tx, actor.vendor_id, product_id, payload).await?;
    tx.commit().await?;
    Ok(Json(ApiOk::new(serde_json::json!({ "registered": true }))))
}

pub async fn list_orders(
    State(state): State<AppState>,
    Authenticated(ctx): Authenticated,
    VendorSelection(selected): VendorSelection,
    Query(filter): Query<OrderFilter>,
) -> Result<Json<ApiOk<Vec<VendorOrderDto>>>, ApiError> {
    let page = filter.page.normalised();
    let (mut tx, actor) = vendor_tx!(state, ctx, selected);
    let orders = vendor_orders::list_orders(
        &mut tx,
        actor.vendor_id,
        filter.status,
        page.limit,
        page.offset,
    )
    .await?;
    tx.commit().await?;
    Ok(Json(ApiOk::new(orders)))
}

pub async fn set_order_status(
    State(state): State<AppState>,
    Authenticated(ctx): Authenticated,
    VendorSelection(selected): VendorSelection,
    Path(order_id): Path<Uuid>,
    Json(payload): Json<VendorOrderStatusRequest>,
) -> Result<Json<ApiOk<VendorOrderDto>>, ApiError> {
    payload.validate()?;
    let (mut tx, actor) = vendor_tx!(state, ctx, selected);
    let order =
        vendor_orders::set_status(&mut tx, &actor.ctx, actor.vendor_id, order_id, payload).await?;
    tx.commit().await?;
    Ok(Json(ApiOk::new(order)))
}

pub async fn request_payout_destination(
    State(state): State<AppState>,
    Authenticated(ctx): Authenticated,
    VendorSelection(selected): VendorSelection,
    Json(payload): Json<PayoutDestinationRequest>,
) -> Result<Json<ApiOk<serde_json::Value>>, ApiError> {
    let (mut tx, actor) = vendor_tx!(state, ctx, selected);
    repo::request_payout_destination(&mut tx, &actor.ctx, actor.vendor_id, payload).await?;
    tx.commit().await?;
    Ok(Json(ApiOk::new(serde_json::json!({
        "status": "pending_approval",
        "message": "An administrator must approve this change before the next payout."
    }))))
}


pub async fn list_products(
    State(state): State<AppState>,
    Authenticated(ctx): Authenticated,
    VendorSelection(selected): VendorSelection,
) -> Result<Json<ApiOk<Vec<VendorProductListItemDto>>>, ApiError> {
    let (mut tx, actor) = vendor_tx!(state, ctx, selected);
    let products = repo::list_products(&mut tx, actor.vendor_id).await?;
    tx.commit().await?;
    Ok(Json(ApiOk::new(products)))
}
