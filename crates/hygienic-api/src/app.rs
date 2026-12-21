use std::{sync::Arc, time::Duration};

use axum::{
    extract::DefaultBodyLimit,
    http::{header, HeaderValue, Method, StatusCode},
    routing::{delete, get, patch, post, put},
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

use crate::{
    addresses, admin, agentapi, appointments, cart, catalogue, checkout, config::Settings,
    consultations, crypto::ContentCipher, health, orders, quote, service_providers, specialists,
    vendor, web,
};

#[derive(Clone)]
pub struct AppState {
    pub settings: Arc<Settings>,
    pub pool: PgPool,
    pub cipher: Arc<ContentCipher>,
}

pub fn build_router(settings: Settings, pool: PgPool) -> Router {
    let cipher =
        ContentCipher::from_env().expect("consultation encryption keys must be configured");

    let origins: Vec<HeaderValue> = settings
        .app
        .allowed_origins
        .iter()
        .map(|origin| origin.parse().expect("invalid allowed origin"))
        .collect();

    let cors = CorsLayer::new()
        .allow_methods([
            Method::GET,
            Method::POST,
            Method::PUT,
            Method::PATCH,
            Method::DELETE,
        ])
        .allow_headers([
            header::AUTHORIZATION,
            header::CONTENT_TYPE,
            header::ACCEPT,
            header::HeaderName::from_static("idempotency-key"),
            header::HeaderName::from_static("x-hygienic-vendor-id"),
        ])
        .allow_origin(origins)
        .allow_credentials(false)
        .max_age(Duration::from_secs(600));

    let state = AppState {
        settings: Arc::new(settings),
        pool,
        cipher: Arc::new(cipher),
    };

    Router::new()
        .merge(web::router(state.clone()))
        .route("/healthz", get(health::healthz))
        .route("/readyz", get(health::readyz))
        .route("/v1/delivery-zones", get(addresses::list_delivery_zones))
        .route(
            "/v1/addresses",
            get(addresses::list_addresses).post(addresses::create_address),
        )
        .route("/v1/catalogue/domains", get(catalogue::list_domains))
        .route("/v1/catalogue/categories", get(catalogue::list_categories))
        .route("/v1/catalogue/search", get(catalogue::search_products))
        .route("/v1/products/:product_id", get(catalogue::product_detail))
        .route("/v1/services", get(service_providers::public_offerings))
        .route(
            "/v1/service-providers",
            post(service_providers::create_provider),
        )
        .route(
            "/v1/me/service-providers",
            get(service_providers::my_providers),
        )
        .route(
            "/v1/service-providers/setup",
            post(service_providers::create_workspace),
        )
        .route(
            "/v1/service-providers/:provider_id/workspace",
            get(service_providers::workspace_profile),
        )
        .route(
            "/v1/service-providers/by-slug/:slug",
            get(service_providers::public_profile),
        )
        .route(
            "/v1/service-providers/:provider_id",
            patch(service_providers::update_provider),
        )
        .route(
            "/v1/service-providers/:provider_id/locations",
            post(service_providers::create_location),
        )
        .route(
            "/v1/service-providers/:provider_id/offerings",
            post(service_providers::create_offering),
        )
        .route(
            "/v1/service-offerings/:offering_id",
            get(service_providers::public_offering).patch(service_providers::update_offering),
        )
        .route(
            "/v1/service-offerings/:offering_id/slots",
            get(appointments::slots),
        )
        .route(
            "/v1/service-offerings/:offering_id/availability",
            get(appointments::list_availability).put(appointments::replace_availability),
        )
        .route(
            "/v1/service-offerings/:offering_id/availability/exceptions",
            post(appointments::add_availability_exception),
        )
        .route("/v1/service-appointments", post(appointments::create))
        .route("/v1/me/service-appointments", get(appointments::list_mine))
        .route(
            "/v1/service-providers/:provider_id/appointments",
            get(appointments::list_provider),
        )
        .route(
            "/v1/service-appointments/:reservation_id/status",
            patch(appointments::update_status),
        )
        .route(
            "/v1/service-appointments/:reservation_id/reschedule",
            post(appointments::reschedule),
        )
        .route(
            "/v1/cart",
            get(cart::get_cart)
                .post(cart::upsert_item)
                .delete(cart::clear_cart),
        )
        .route(
            "/v1/cart/items/:variant_id",
            post(cart::upsert_item_by_path).delete(cart::delete_item),
        )
        .route("/v1/quotes", post(quote::create_quote))
        .route("/v1/quotes/:quote_id/confirm", post(quote::confirm_quote))
        .route("/v1/checkout", post(checkout::checkout))
        .route("/v1/orders", get(orders::list_orders))
        .route("/v1/orders/:order_id", get(orders::get_order))
        .route("/v1/vendors/register", post(vendor::register_vendor))
        .route(
            "/v1/vendor",
            get(vendor::my_vendor).patch(vendor::update_vendor),
        )
        .route(
            "/v1/vendor/products",
            get(vendor::list_products).post(vendor::create_product),
        )
        .route(
            "/v1/vendor/products/:product_id",
            put(vendor::update_product),
        )
        .route(
            "/v1/vendor/products/:product_id/status",
            patch(vendor::set_product_status),
        )
        .route(
            "/v1/vendor/products/:product_id/variants",
            post(vendor::create_variant),
        )
        .route(
            "/v1/vendor/products/:product_id/variants/:variant_id",
            put(vendor::update_variant),
        )
        .route(
            "/v1/vendor/variants/:variant_id/stock",
            post(vendor::adjust_stock),
        )
        .route(
            "/v1/vendor/products/:product_id/images",
            post(vendor::register_image),
        )
        .route("/v1/vendor/orders", get(vendor::list_orders))
        .route(
            "/v1/vendor/orders/:order_id/status",
            patch(vendor::set_order_status),
        )
        .route(
            "/v1/vendor/payout-destination",
            post(vendor::request_payout_destination),
        )
        .route("/v1/specialists", get(consultations::search))
        .route("/v1/specialists/apply", post(specialists::apply))
        .route(
            "/v1/specialist",
            get(specialists::dashboard).patch(specialists::update_profile),
        )
        .route("/v1/specialist/services", post(specialists::create_service))
        .route(
            "/v1/specialist/services/:service_id",
            put(specialists::update_service),
        )
        .route(
            "/v1/specialist/availability",
            get(specialists::list_availability).put(specialists::replace_availability),
        )
        .route(
            "/v1/specialist/availability/exceptions",
            post(specialists::add_exception),
        )
        .route(
            "/v1/specialist/bookings/:booking_id/complete",
            post(specialists::complete_consultation),
        )
        .route(
            "/v1/specialists/:specialist_id/services",
            get(consultations::list_services),
        )
        .route(
            "/v1/specialists/:specialist_id/slots",
            get(consultations::slots),
        )
        .route(
            "/v1/bookings",
            get(consultations::list_bookings).post(consultations::create_booking),
        )
        .route(
            "/v1/bookings/:booking_id/status",
            patch(consultations::change_status),
        )
        .route(
            "/v1/bookings/:booking_id/messages",
            get(consultations::list_messages).post(consultations::send_message),
        )
        .route(
            "/v1/bookings/:booking_id/review",
            post(consultations::review),
        )
        .route("/v1/agents", get(agentapi::list).post(agentapi::create))
        .route("/v1/agents/:agent_id", delete(agentapi::revoke))
        .route(
            "/agent/v1/cart",
            get(agentapi::get_cart).post(agentapi::upsert_item),
        )
        .route("/agent/v1/quotes", post(agentapi::create_quote))
        .route("/agent/v1/checkout", post(agentapi::checkout))
        .route(
            "/v1/admin/vendors/:vendor_id/moderate",
            post(admin::moderate_vendor),
        )
        .route(
            "/v1/admin/specialists/:specialist_id/moderate",
            post(admin::moderate_specialist),
        )
        .route(
            "/v1/admin/service-providers/:provider_id/moderate",
            post(admin::moderate_service_provider),
        )
        .route(
            "/v1/admin/products/:product_id/moderate",
            post(admin::moderate_product),
        )
        .route(
            "/v1/admin/bookings/:booking_id/messages",
            post(admin::read_sensitive_messages),
        )
        .route(
            "/v1/admin/payout-destination-changes/:change_id",
            post(admin::decide_payout_destination),
        )
        .with_state(state.clone())
        .layer(axum::middleware::from_fn_with_state(
            state,
            crate::http::middleware::anonymous_rate_limit,
        ))
        .layer(CompressionLayer::new())
        .layer(SetSensitiveRequestHeadersLayer::new([
            header::AUTHORIZATION,
        ]))
        .layer(SetResponseHeaderLayer::if_not_present(
            header::HeaderName::from_static("x-content-type-options"),
            HeaderValue::from_static("nosniff"),
        ))
        .layer(SetResponseHeaderLayer::if_not_present(
            header::HeaderName::from_static("x-frame-options"),
            HeaderValue::from_static("DENY"),
        ))
        .layer(SetResponseHeaderLayer::if_not_present(
            header::HeaderName::from_static("strict-transport-security"),
            HeaderValue::from_static("max-age=31536000"),
        ))
        .layer(SetResponseHeaderLayer::if_not_present(
            header::HeaderName::from_static("referrer-policy"),
            HeaderValue::from_static("strict-origin-when-cross-origin"),
        ))
        .layer(PropagateRequestIdLayer::x_request_id())
        .layer(SetRequestIdLayer::x_request_id(MakeRequestUuid))
        .layer(TimeoutLayer::with_status_code(
            StatusCode::REQUEST_TIMEOUT,
            Duration::from_secs(15),
        ))
        // Keep public JSON/form requests bounded independently of the timeout.
        .layer(DefaultBodyLimit::max(2 * 1024 * 1024))
        .layer(TraceLayer::new_for_http())
        .layer(cors)
}
