use std::{sync::Arc, time::Duration};

use axum::{
    http::{header, HeaderValue, Method, StatusCode},
    routing::{get, post},
    Router,
};
use sqlx::PgPool;
use tower_http::{
    compression::CompressionLayer,
    cors::CorsLayer,
    request_id::{MakeRequestUuid, PropagateRequestIdLayer, SetRequestIdLayer},
    sensitive_headers::SetSensitiveRequestHeadersLayer,
    set_header::SetResponseHeaderLayer,
    timeout::TimeoutLayer,
    trace::TraceLayer,
};

use crate::{cart, catalogue, checkout, config::Settings, health, orders, quote};

#[derive(Clone)]
pub struct AppState {
    pub settings: Arc<Settings>,
    pub pool: PgPool,
}

pub fn build_router(settings: Settings, pool: PgPool) -> Router {
    let allowed_origins: Vec<HeaderValue> = settings.app.allowed_origins.iter()
        .map(|origin| origin.parse::<HeaderValue>().expect("APP_ALLOWED_ORIGINS must contain valid origins"))
        .collect();
    let cors = CorsLayer::new()
        .allow_methods([Method::GET, Method::POST, Method::PATCH, Method::DELETE])
        .allow_headers([header::AUTHORIZATION, header::CONTENT_TYPE, header::ACCEPT,
            header::HeaderName::from_static("idempotency-key")])
        .allow_origin(allowed_origins)
        .allow_credentials(false)
        .max_age(Duration::from_secs(600));

    let state = AppState { settings: Arc::new(settings), pool };
    Router::new()
        .route("/healthz", get(health::healthz))
        .route("/readyz", get(health::readyz))
        .route("/v1/catalogue/domains", get(catalogue::list_domains))
        .route("/v1/catalogue/categories", get(catalogue::list_categories))
        .route("/v1/catalogue/search", get(catalogue::search_products))
        .route("/v1/products/:product_id", get(catalogue::product_detail))
        .route("/v1/cart", get(cart::get_cart).post(cart::upsert_item).delete(cart::clear_cart))
        .route("/v1/cart/items/:variant_id", post(cart::upsert_item_by_path).delete(cart::delete_item))
        .route("/v1/quotes", post(quote::create_quote))
        .route("/v1/quotes/:quote_id/confirm", post(quote::confirm_quote))
        .route("/v1/checkout", post(checkout::checkout))
        .route("/v1/orders", get(orders::list_orders))
        .route("/v1/orders/:order_id", get(orders::get_order))
        .with_state(state)
        .layer(CompressionLayer::new())
        .layer(SetSensitiveRequestHeadersLayer::new([header::AUTHORIZATION]))
        .layer(SetResponseHeaderLayer::if_not_present(header::HeaderName::from_static("x-content-type-options"), HeaderValue::from_static("nosniff")))
        .layer(SetResponseHeaderLayer::if_not_present(header::HeaderName::from_static("referrer-policy"), HeaderValue::from_static("strict-origin-when-cross-origin")))
        .layer(PropagateRequestIdLayer::x_request_id())
        .layer(SetRequestIdLayer::x_request_id(MakeRequestUuid))
        .layer(TimeoutLayer::with_status_code(StatusCode::REQUEST_TIMEOUT, Duration::from_secs(15)))
        .layer(TraceLayer::new_for_http())
        .layer(cors)
}
