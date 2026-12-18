use axum::http::{header, HeaderMap, HeaderName, HeaderValue, StatusCode};
use axum::Json;
use axum::{
    body::{to_bytes, Body},
    extract::{Form, Path, Query, State},
    http::Request,
    middleware::{self, Next},
    response::{Html, IntoResponse, Redirect, Response},
    routing::{get, post},
    Router,
};
use hygienic_web::{
    AccountPage, AddressPage, AddressView, AdminCategoryOption, AdminDashboardPage, AdminQueueItem,
    AdminQueuePage, AdminSensitivePage, AgentCreatedPage, AgentSummaryView, AgentsPage,
    AvailabilityRuleView, BookingStatusFragment, BookingView, BookingsPage, CartItemView, CartPage,
    CategoryView, ConsultMessageView, ConsultRoomPage, DeliveryZoneView, DiscoverPage, DomainView,
    HelpPage, HomePage, MessageItemFragment, MessageListFragment, MessagePage, OrderDetailPage,
    OrderItemView, OrderView, OrdersPage, PaymentPendingPage, PaymentStatusFragment,
    PendingOrderView, ProductCard, ProductPage, ReviewLineView, ReviewPage, ReviewVendorView,
    SearchResultsFragment, ShopPage, ShopPortalPage, SignInPage, SlotGridPage, SlotView,
    SpecialistAvailabilityPage, SpecialistBookingRow, SpecialistBookingsPage, SpecialistCardView,
    SpecialistCategoryView, SpecialistDashboardPage, SpecialistProfilePage, SpecialistServiceView,
    SpecialistServicesPage, SpecialistsPage, VariantView, VendorCategoryView, VendorDashboardPage,
    VendorInventoryPage, VendorInventoryRow, VendorOrderRow, VendorOrdersPage,
    VendorProductFormPage, VendorProductRow, VendorProductsPage, VendorRegistrationPage,
    VendorSummaryView, VendorVariantRow, VendorVariantsPage, VerifyPage,
};
use rand::RngCore;
use serde::Deserialize;
use sqlx::Row;
use tower_http::services::ServeDir;
use validator::Validate;

use crate::{
    app::AppState,
    catalogue::{
        dto::{CategoryQuery, ProductSearchQuery},
        repo,
    },
    error::ApiError,
};

pub mod status;

pub fn router(state: AppState) -> Router<AppState> {
    Router::new()
        .nest_service("/static", ServeDir::new("static"))
        .route("/robots.txt", get(robots_txt))
        .route("/sitemap.xml", get(sitemap))
        .route("/", get(home))
        .route("/discover", get(discover))
        .route("/search", get(search))
        .route("/partials/search", get(search_fragment))
        .route("/c/:category_slug", get(category))
        .route("/p/:vendor_slug/:product_slug", get(product))
        .route("/account", get(account))
        .route(
            "/account/agents",
            get(agents_page).post(create_agent_from_form),
        )
        .route(
            "/account/agents/:agent_id/revoke",
            post(revoke_agent_from_form),
        )
        .route("/practice", get(specialist_dashboard))
        .route("/practice/bookings", get(specialist_bookings))
        .route(
            "/practice/bookings/:booking_id/start",
            post(specialist_start_booking),
        )
        .route(
            "/practice/bookings/:booking_id/no-show",
            post(specialist_no_show),
        )
        .route(
            "/practice/bookings/:booking_id/complete",
            post(specialist_complete_booking),
        )
        .route(
            "/practice/services",
            get(specialist_services).post(specialist_create_service),
        )
        .route(
            "/practice/availability",
            get(specialist_availability).post(specialist_add_availability),
        )
        .route("/admin", get(admin_dashboard))
        .route("/admin/vendors", get(admin_queue_vendors))
        .route("/admin/specialists", get(admin_queue_specialists))
        .route("/admin/products", get(admin_queue_products))
        .route(
            "/admin/vendors/:entity_id/decision",
            post(admin_vendor_decision),
        )
        .route(
            "/admin/specialists/:entity_id/decision",
            post(admin_specialist_decision),
        )
        .route(
            "/admin/specialists/:entity_id/categories",
            post(admin_specialist_categories),
        )
        .route(
            "/admin/products/:entity_id/decision",
            post(admin_product_decision),
        )
        .route(
            "/admin/payout-destination-changes",
            get(admin_queue_payout_changes),
        )
        .route(
            "/admin/payout-destination-changes/:change_id/decision",
            post(admin_payout_decision),
        )
        .route(
            "/admin/bookings/:booking_id/access",
            get(admin_sensitive_page).post(admin_read_sensitive),
        )
        .route("/orders", get(orders_page))
        .route("/orders/:order_number", get(order_detail))
        .route("/sign-in", get(sign_in).post(request_email_code))
        .route("/verify", get(verify_code_page).post(verify_email_code))
        .route("/sign-out", post(sign_out))
        .route("/session/refresh", post(refresh_session))
        .route(
            "/checkout/address",
            get(checkout_address).post(save_checkout_address),
        )
        .route(
            "/checkout/review",
            get(checkout_review).post(create_checkout_quote),
        )
        .route("/checkout/confirm", post(confirm_checkout_quote))
        .route("/checkout/place", post(place_checkout_order))
        .route(
            "/partials/orders/:order_id/status",
            get(order_payment_status),
        )
        .route("/cart", get(cart_page))
        .route("/cart/items", post(add_cart_item))
        .route("/cart/items/:variant_id/remove", post(remove_cart_item))
        .route("/consult", get(consult))
        .route("/consult/:specialist_slug", get(specialist_profile))
        .route(
            "/partials/specialists/:specialist_id/slots",
            get(specialist_slots),
        )
        .route("/consult/:specialist_slug/book", post(create_booking))
        .route("/bookings", get(bookings_page))
        .route("/bookings/:booking_id", get(consult_room))
        .route(
            "/partials/bookings/:booking_id/messages",
            get(booking_messages),
        )
        .route("/bookings/:booking_id/messages", post(send_booking_message))
        .route("/bookings/:booking_id/review", post(review_booking))
        .route("/partials/bookings/:booking_id/status", get(booking_status))
        .route("/help", get(help_placeholder))
        .route("/shop", get(shop_portal))
        .route("/shop/dashboard", get(vendor_dashboard))
        .route(
            "/shop/register",
            get(vendor_register_page).post(vendor_register),
        )
        .route("/shop/products", get(vendor_products))
        .route("/shop/orders", get(vendor_orders))
        .route(
            "/shop/orders/:order_id/status",
            post(update_vendor_order_status),
        )
        .route("/shop/inventory", get(vendor_inventory))
        .route("/shop/inventory/:variant_id", post(adjust_vendor_stock))
        .route(
            "/shop/products/new",
            get(new_vendor_product_page).post(create_vendor_product),
        )
        .route(
            "/shop/products/:product_id/variants",
            get(vendor_product_variants).post(create_vendor_variant),
        )
        .route(
            "/shop/products/:product_id/submit",
            post(submit_vendor_product),
        )
        .route("/shop/:vendor_slug", get(shopfront))
        .layer(middleware::from_fn_with_state(state, csrf_middleware))
}

async fn csrf_middleware(
    State(state): State<AppState>,
    mut request: Request<Body>,
    next: Next,
) -> Response {
    let csrf_key = match crate::csrf::key_from_env() {
        Ok(key) => key,
        Err(_) => return StatusCode::SERVICE_UNAVAILABLE.into_response(),
    };
    let method = request.method().clone();
    let request_path = request.uri().path().to_string();
    let is_partial = request_path.starts_with("/partials/");
    let existing_csrf = request_cookie(request.headers(), "hyg_csrf");
    let mut token_bytes = [0_u8; 32];
    let csrf_cookie = if let Some(value) = existing_csrf.clone() {
        value
    } else {
        rand::rngs::OsRng.fill_bytes(&mut token_bytes);
        use base64::Engine;
        base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(token_bytes)
    };
    let csrf_signature = crate::csrf::sign(&csrf_key, &csrf_cookie);

    if !matches!(
        method,
        axum::http::Method::GET | axum::http::Method::HEAD | axum::http::Method::OPTIONS
    ) {
        let header_token = request
            .headers()
            .get("x-csrf-token")
            .and_then(|value| value.to_str().ok())
            .map(str::to_owned);
        let (parts, body) = request.into_parts();
        let bytes = match to_bytes(body, 1024 * 1024).await {
            Ok(bytes) => bytes,
            Err(_) => return StatusCode::BAD_REQUEST.into_response(),
        };
        let form_token = if header_token.is_none() {
            url::form_urlencoded::parse(&bytes)
                .find(|(key, _)| key == "csrf_token")
                .map(|(_, value)| value.into_owned())
        } else {
            None
        };
        let supplied = header_token.or(form_token);
        let valid = supplied
            .as_deref()
            .is_some_and(|value| crate::csrf::verify(&csrf_key, &csrf_cookie, value));
        if !valid || existing_csrf.is_none() {
            return StatusCode::FORBIDDEN.into_response();
        }
        request = Request::from_parts(parts, Body::from(bytes));
    }

    let mut refreshed: Option<SupabaseSessionResponse> = None;
    if let Some(access_token) = request_cookie(request.headers(), "hyg_at") {
        let exp = jwt_exp(&access_token);
        if exp.is_some_and(|expires| expires <= chrono::Utc::now().timestamp() + 120)
            && request_path != "/sign-out"
            && request_path != "/session/refresh"
        {
            let refresh_token = request_cookie(request.headers(), "hyg_rt");
            let session = match refresh_token {
                Some(refresh_token) => refresh_supabase_session(&state, &refresh_token).await,
                None => None,
            };
            match session {
                Some(session) => {
                    set_request_cookie(request.headers_mut(), "hyg_at", &session.access_token);
                    set_request_cookie(request.headers_mut(), "hyg_rt", &session.refresh_token);
                    refreshed = Some(session);
                }
                None => {
                    let path = request
                        .uri()
                        .path_and_query()
                        .map(|value| value.as_str())
                        .unwrap_or("/");
                    let encoded =
                        url::form_urlencoded::byte_serialize(path.as_bytes()).collect::<String>();
                    let mut response =
                        Redirect::to(&format!("/sign-in?next={encoded}")).into_response();
                    clear_session_cookies(&mut response, state.settings.app.env == "production");
                    return response;
                }
            }
        }
    }
    if let Some(access_token) = request_cookie(request.headers(), "hyg_at") {
        if let Ok(value) = HeaderValue::from_str(&format!("Bearer {access_token}")) {
            request.headers_mut().insert(header::AUTHORIZATION, value);
        }
    }

    let mut response = next.run(request).await;

    let mut nonce_bytes = [0_u8; 18];
    rand::rngs::OsRng.fill_bytes(&mut nonce_bytes);
    use base64::Engine;
    let nonce = base64::engine::general_purpose::STANDARD_NO_PAD.encode(nonce_bytes);
    let storage_origin = url::Url::parse(state.settings.auth.supabase_url.as_str())
        .ok()
        .map(|url| url.origin().ascii_serialization())
        .unwrap_or_else(|| "'none'".to_string());
    let mut csp = format!(
        "default-src 'self'; script-src 'self' 'nonce-{nonce}'; style-src 'self'; img-src 'self' {storage_origin} data:; font-src 'self'; connect-src 'self'; form-action 'self'; frame-ancestors 'none'; base-uri 'none'; object-src 'none'"
    );
    let production = state.settings.app.env == "production";
    if production {
        csp.push_str("; upgrade-insecure-requests");
    }
    if let Ok(value) = HeaderValue::from_str(&csp) {
        response
            .headers_mut()
            .insert(HeaderName::from_static("content-security-policy"), value);
    }
    response.headers_mut().insert(
        HeaderName::from_static("x-content-type-options"),
        HeaderValue::from_static("nosniff"),
    );
    response.headers_mut().insert(
        HeaderName::from_static("referrer-policy"),
        HeaderValue::from_static("strict-origin-when-cross-origin"),
    );
    response.headers_mut().insert(
        HeaderName::from_static("permissions-policy"),
        HeaderValue::from_static("camera=(), microphone=(), geolocation=(), payment=()"),
    );
    response.headers_mut().insert(
        HeaderName::from_static("cross-origin-opener-policy"),
        HeaderValue::from_static("same-origin"),
    );
    if production {
        response.headers_mut().insert(
            HeaderName::from_static("strict-transport-security"),
            HeaderValue::from_static("max-age=31536000; includeSubDomains"),
        );
    }

    let private_path = request_path == "/cart"
        || request_path.starts_with("/checkout")
        || request_path.starts_with("/account")
        || request_path.starts_with("/orders")
        || request_path.starts_with("/bookings")
        || request_path.starts_with("/shop")
        || request_path.starts_with("/practice")
        || request_path.starts_with("/admin")
        || request_path.starts_with("/sign-in")
        || request_path.starts_with("/verify")
        || request_path.starts_with("/partials/orders/")
        || request_path.starts_with("/partials/bookings/");
    if private_path {
        response
            .headers_mut()
            .insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    }

    if existing_csrf.is_none() {
        let secure = if state.settings.app.env == "production" {
            "; Secure"
        } else {
            ""
        };
        if let Ok(value) = HeaderValue::from_str(&format!(
            "hyg_csrf={csrf_cookie}; HttpOnly; SameSite=Lax; Path=/; Max-Age=2592000{secure}"
        )) {
            response.headers_mut().append(header::SET_COOKIE, value);
        }
    }
    if let Some(session) = refreshed {
        set_session_cookies(
            &mut response,
            &session,
            state.settings.app.env == "production",
        );
    }
    if is_partial {
        response
            .headers_mut()
            .insert(header::VARY, HeaderValue::from_static("HX-Request"));
    }
    let is_html = response
        .headers()
        .get(header::CONTENT_TYPE)
        .and_then(|value| value.to_str().ok())
        .is_some_and(|value| value.starts_with("text/html"));
    if is_html {
        let (parts, body) = response.into_parts();
        let bytes = match to_bytes(body, 4 * 1024 * 1024).await {
            Ok(bytes) => bytes,
            Err(_) => return StatusCode::INTERNAL_SERVER_ERROR.into_response(),
        };
        let html = String::from_utf8_lossy(&bytes);
        let mut output = String::with_capacity(html.len() + 256);
        let mut cursor = 0;
        while let Some(relative) = html[cursor..].find("<form") {
            let start = cursor + relative;
            output.push_str(&html[cursor..start]);
            let Some(tag_offset) = html[start..].find('>') else {
                output.push_str(&html[start..]);
                cursor = html.len();
                break;
            };
            let end = start + tag_offset + 1;
            let tag = &html[start..end];
            output.push_str(tag);
            let tag_lower = tag.to_ascii_lowercase();
            let posts = tag_lower.contains("method=\"post\"")
                || tag_lower.contains("method='post'")
                || tag_lower.contains("hx-post=");
            if posts {
                output.push_str(&format!(
                    "<input type=\"hidden\" name=\"csrf_token\" value=\"{csrf_signature}\">"
                ));
            }
            cursor = end;
        }
        output.push_str(&html[cursor..]);
        if !output.contains("hx-headers=") {
            output = output.replacen(
                "<body",
                &format!("<body hx-headers='{{\"x-csrf-token\":\"{csrf_signature}\"}}'"),
                1,
            );
        }
        let mut response = Response::from_parts(parts, Body::from(output));
        response.headers_mut().remove(header::CONTENT_LENGTH);
        response
    } else {
        response
    }
}

fn request_cookie(headers: &HeaderMap, name: &str) -> Option<String> {
    headers
        .get_all(header::COOKIE)
        .iter()
        .filter_map(|value| value.to_str().ok())
        .flat_map(|value| value.split(';'))
        .find_map(|pair| {
            let (key, value) = pair.trim().split_once('=')?;
            (key == name && !value.is_empty()).then(|| value.to_string())
        })
}

fn set_request_cookie(headers: &mut HeaderMap, name: &str, value: &str) {
    let mut cookies: Vec<String> = headers
        .get(header::COOKIE)
        .and_then(|value| value.to_str().ok())
        .unwrap_or_default()
        .split(';')
        .filter_map(|pair| {
            let pair = pair.trim();
            let (key, _) = pair.split_once('=')?;
            (key != name).then(|| pair.to_string())
        })
        .collect();
    cookies.push(format!("{name}={value}"));
    if let Ok(value) = HeaderValue::from_str(&cookies.join("; ")) {
        headers.insert(header::COOKIE, value);
    }
}

fn jwt_exp(token: &str) -> Option<i64> {
    use base64::Engine;
    let payload = token.split('.').nth(1)?;
    let bytes = base64::engine::general_purpose::URL_SAFE_NO_PAD
        .decode(payload)
        .ok()?;
    serde_json::from_slice::<serde_json::Value>(&bytes)
        .ok()?
        .get("exp")?
        .as_i64()
}

async fn refresh_supabase_session(
    state: &AppState,
    refresh_token: &str,
) -> Option<SupabaseSessionResponse> {
    let anon_key = std::env::var("SUPABASE_ANON_KEY").ok()?;
    let endpoint = format!(
        "{}/auth/v1/token?grant_type=refresh_token",
        state
            .settings
            .auth
            .supabase_url
            .as_str()
            .trim_end_matches('/')
    );
    let response = reqwest::Client::new()
        .post(endpoint)
        .header("apikey", anon_key)
        .json(&serde_json::json!({ "refresh_token": refresh_token }))
        .timeout(std::time::Duration::from_secs(10))
        .send()
        .await
        .ok()?;
    if !response.status().is_success() {
        return None;
    }
    response.json::<SupabaseSessionResponse>().await.ok()
}

fn set_session_cookies(response: &mut Response, session: &SupabaseSessionResponse, secure: bool) {
    let secure_flag = if secure { "; Secure" } else { "" };
    let access_age = session.expires_in.saturating_sub(60).max(1);
    for cookie in [
        format!(
            "hyg_at={}; HttpOnly; SameSite=Lax; Path=/; Max-Age={}{}",
            session.access_token, access_age, secure_flag
        ),
        format!(
            "hyg_rt={}; HttpOnly; SameSite=Lax; Path=/; Max-Age=2592000{}",
            session.refresh_token, secure_flag
        ),
    ] {
        if let Ok(value) = HeaderValue::from_str(&cookie) {
            response.headers_mut().append(header::SET_COOKIE, value);
        }
    }
}

fn clear_session_cookies(response: &mut Response, secure: bool) {
    let secure_flag = if secure { "; Secure" } else { "" };
    for name in ["hyg_at", "hyg_rt", "hyg_csrf", "hyg_csrf_sig"] {
        if let Ok(value) = HeaderValue::from_str(&format!(
            "{name}=; HttpOnly; SameSite=Lax; Path=/; Max-Age=0{secure_flag}"
        )) {
            response.headers_mut().append(header::SET_COOKIE, value);
        }
    }
}

#[derive(Debug, Deserialize, Default)]
struct BrowseQuery {
    q: Option<String>,
    domain: Option<String>,
}

async fn robots_txt(State(state): State<AppState>) -> Response {
    let base = state.settings.app.base_url.origin().ascii_serialization();
    let body = format!(
        "User-agent: *\nDisallow: /cart\nDisallow: /checkout\nDisallow: /account\nDisallow: /orders\nDisallow: /bookings\nDisallow: /shop\nDisallow: /practice\nDisallow: /admin\nDisallow: /partials\nSitemap: {base}/sitemap.xml\n"
    );
    let mut response = body.into_response();
    response.headers_mut().insert(
        header::CONTENT_TYPE,
        HeaderValue::from_static("text/plain; charset=utf-8"),
    );
    response.headers_mut().insert(
        header::CACHE_CONTROL,
        HeaderValue::from_static("public, max-age=3600"),
    );
    response
}

async fn sitemap(State(state): State<AppState>) -> Result<Response, ApiError> {
    let base = state.settings.app.base_url.origin().ascii_serialization();
    let mut urls = vec![
        format!("{base}/"),
        format!("{base}/discover"),
        format!("{base}/consult"),
    ];

    let categories = sqlx::query(
        "SELECT slug::text AS slug FROM app.categories WHERE is_active = true AND restricted = false ORDER BY sort_order, slug"
    )
    .fetch_all(&state.pool)
    .await?;
    for row in categories {
        let slug: String = row.get("slug");
        urls.push(format!("{base}/c/{}", xml_escape(&slug)));
    }

    let products = sqlx::query(
        "SELECT v.slug::text AS vendor_slug, p.slug::text AS product_slug
         FROM app.products p
         JOIN app.vendors v ON v.id = p.vendor_id
         JOIN app.categories c ON c.id = p.category_id
         WHERE p.status = 'active' AND p.deleted_at IS NULL
           AND v.status = 'approved' AND v.deleted_at IS NULL
           AND c.is_active = true AND c.restricted = false
         ORDER BY p.updated_at DESC
         LIMIT 5000",
    )
    .fetch_all(&state.pool)
    .await?;
    for row in products {
        let vendor_slug: String = row.get("vendor_slug");
        let product_slug: String = row.get("product_slug");
        urls.push(format!(
            "{base}/p/{}/{}",
            xml_escape(&vendor_slug),
            xml_escape(&product_slug)
        ));
    }

    let specialists = sqlx::query(
        "SELECT slug::text AS slug FROM app.specialists
         WHERE status = 'approved' AND deleted_at IS NULL
         ORDER BY updated_at DESC LIMIT 2000",
    )
    .fetch_all(&state.pool)
    .await?;
    for row in specialists {
        let slug: String = row.get("slug");
        urls.push(format!("{base}/consult/{}", xml_escape(&slug)));
    }

    let mut body = String::from(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<urlset xmlns=\"http://www.sitemaps.org/schemas/sitemap/0.9\">\n"
    );
    for url in urls {
        body.push_str("  <url><loc>");
        body.push_str(&xml_escape(&url));
        body.push_str("</loc></url>\n");
    }
    body.push_str("</urlset>\n");
    let mut response = body.into_response();
    response.headers_mut().insert(
        header::CONTENT_TYPE,
        HeaderValue::from_static("application/xml; charset=utf-8"),
    );
    response.headers_mut().insert(
        header::CACHE_CONTROL,
        HeaderValue::from_static("public, max-age=3600"),
    );
    Ok(response)
}

fn xml_escape(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&apos;")
}

async fn home(State(state): State<AppState>) -> Result<Response, ApiError> {
    let domains = repo::list_domains(&state.pool).await?;
    let categories =
        repo::list_categories(&state.pool, CategoryQuery { domain_slug: None }).await?;
    let products = repo::search_products(
        &state.pool,
        ProductSearchQuery {
            q: None,
            category: None,
            domain: None,
            vendor: None,
            limit: 8,
            offset: 0,
        },
    )
    .await?;
    render(HomePage {
        title: "Care essentials, closer to home".into(),
        description:
            "Find everyday hygiene and personal-care essentials from approved Kampala shops.".into(),
        domains: domains
            .into_iter()
            .map(|d| DomainView {
                name: d.name,
                slug: d.slug,
                blurb: d.blurb.unwrap_or_default(),
                icon: d.icon.unwrap_or_else(|| "✳".into()),
            })
            .collect(),
        categories: categories
            .into_iter()
            .map(|c| CategoryView {
                name: c.name,
                slug: c.slug,
            })
            .collect(),
        products: products
            .items
            .into_iter()
            .map(|p| product_card(&state, p))
            .collect(),
    })
}

async fn discover(
    State(state): State<AppState>,
    Query(query): Query<BrowseQuery>,
) -> Result<Response, ApiError> {
    let categories = repo::list_categories(
        &state.pool,
        CategoryQuery {
            domain_slug: query.domain.clone(),
        },
    )
    .await?;
    let products = repo::search_products(
        &state.pool,
        ProductSearchQuery {
            q: query.q.clone(),
            category: None,
            domain: query.domain,
            vendor: None,
            limit: 24,
            offset: 0,
        },
    )
    .await?;
    render(DiscoverPage {
        title: "Discover essentials".into(),
        description: "Browse personal-care and hygiene essentials from approved shops.".into(),
        heading: "Find what you need".into(),
        query: query.q.unwrap_or_default(),
        categories: categories
            .into_iter()
            .map(|c| CategoryView {
                name: c.name,
                slug: c.slug,
            })
            .collect(),
        products: products
            .items
            .into_iter()
            .map(|p| product_card(&state, p))
            .collect(),
    })
}

async fn search(
    State(state): State<AppState>,
    Query(query): Query<BrowseQuery>,
) -> Result<Response, ApiError> {
    let categories = repo::list_categories(
        &state.pool,
        CategoryQuery {
            domain_slug: query.domain.clone(),
        },
    )
    .await?;
    let products = repo::search_products(
        &state.pool,
        ProductSearchQuery {
            q: query.q.clone(),
            category: None,
            domain: query.domain,
            vendor: None,
            limit: 24,
            offset: 0,
        },
    )
    .await?;
    let heading = match query.q.as_deref() {
        Some(q) if !q.trim().is_empty() => format!("Results for “{}”", q.trim()),
        _ => "Search products".into(),
    };
    render(DiscoverPage {
        title: "Search results".into(),
        description: "Search approved Hygienic shop products.".into(),
        heading,
        query: query.q.unwrap_or_default(),
        categories: categories
            .into_iter()
            .map(|c| CategoryView {
                name: c.name,
                slug: c.slug,
            })
            .collect(),
        products: products
            .items
            .into_iter()
            .map(|p| product_card(&state, p))
            .collect(),
    })
}

async fn search_fragment(
    State(state): State<AppState>,
    Query(query): Query<BrowseQuery>,
) -> Result<Response, ApiError> {
    let products = repo::search_products(
        &state.pool,
        ProductSearchQuery {
            q: query.q,
            category: None,
            domain: query.domain,
            vendor: None,
            limit: 24,
            offset: 0,
        },
    )
    .await?;
    render(SearchResultsFragment {
        products: products
            .items
            .into_iter()
            .map(|p| product_card(&state, p))
            .collect(),
    })
}

async fn category(
    State(state): State<AppState>,
    Path(category_slug): Path<String>,
) -> Result<Response, ApiError> {
    let categories =
        repo::list_categories(&state.pool, CategoryQuery { domain_slug: None }).await?;
    let selected = categories
        .iter()
        .find(|c| c.slug == category_slug)
        .ok_or(ApiError::NotFound)?;
    let heading = selected.name.clone();
    let products = repo::search_products(
        &state.pool,
        ProductSearchQuery {
            q: None,
            category: Some(category_slug),
            domain: None,
            vendor: None,
            limit: 24,
            offset: 0,
        },
    )
    .await?;
    render(DiscoverPage {
        title: heading.clone(),
        description: format!("Browse {} from approved Hygienic shops.", heading),
        heading,
        query: String::new(),
        categories: categories
            .into_iter()
            .map(|c| CategoryView {
                name: c.name,
                slug: c.slug,
            })
            .collect(),
        products: products
            .items
            .into_iter()
            .map(|p| product_card(&state, p))
            .collect(),
    })
}

async fn product(
    State(state): State<AppState>,
    Path((vendor_slug, product_slug)): Path<(String, String)>,
) -> Result<Response, ApiError> {
    let row = sqlx::query(
        "SELECT p.id FROM app.products p JOIN app.vendors v ON v.id = p.vendor_id
         WHERE p.slug::text = $1 AND v.slug::text = $2 AND p.status = 'active'
           AND p.deleted_at IS NULL AND v.status = 'approved' AND v.deleted_at IS NULL",
    )
    .bind(&product_slug)
    .bind(&vendor_slug)
    .fetch_optional(&state.pool)
    .await?;
    let id = row
        .map(|r| r.get::<uuid::Uuid, _>("id"))
        .ok_or(ApiError::NotFound)?;
    let p = repo::product_detail(&state.pool, id)
        .await?
        .ok_or(ApiError::NotFound)?;
    let storage = format!(
        "{}/storage/v1/object/public/product-media/",
        state
            .settings
            .auth
            .supabase_url
            .as_str()
            .trim_end_matches('/')
    );
    let hero = p
        .images
        .first()
        .map(|i| format!("{}{}", storage, i.object_key))
        .unwrap_or_default();
    let image_alt = p
        .images
        .first()
        .map(|i| i.alt_text.clone())
        .unwrap_or_default();
    let mut select_first_available = true;
    let variants: Vec<VariantView> = p
        .variants
        .into_iter()
        .map(|v| {
            let selected = v.available_qty > 0 && select_first_available;
            if selected {
                select_first_available = false;
            }
            VariantView {
                id: v.id.to_string(),
                label: v.label,
                price: format!("UGX {}", v.price_ugx),
                availability: if v.available_qty <= 0 {
                    "Out of stock".into()
                } else if v.available_qty <= 5 {
                    format!("Only {} left", v.available_qty)
                } else {
                    "In stock".into()
                },
                disabled: v.available_qty <= 0,
                selected,
            }
        })
        .collect();
    let name = p.name;
    let description = p.description.unwrap_or_default();
    let has_available_variant = variants
        .iter()
        .any(|variant: &VariantView| !variant.disabled);
    render(ProductPage {
        title: name.clone(),
        description: if description.is_empty() {
            "Product details from an approved Hygienic shop.".into()
        } else {
            description.clone()
        },
        name,
        brand: p.brand.unwrap_or_default(),
        vendor_name: p.vendor_name,
        vendor_slug: p.vendor_slug,
        product_slug: p.slug,
        hero_image: hero,
        image_alt,
        product_description: description,
        ingredients: p.ingredients.unwrap_or_default(),
        usage_notes: p.usage_notes.unwrap_or_default(),
        variants,
        has_available_variant,
    })
}

#[derive(Debug, Deserialize, Default)]
struct SpecialistBrowseQuery {
    specialist_type: Option<String>,
    mode: Option<String>,
}

async fn consult(
    State(state): State<AppState>,
    Query(query): Query<SpecialistBrowseQuery>,
) -> Result<Response, ApiError> {
    let results = crate::consultations::service::search_specialists(
        &state.pool,
        crate::consultations::dto::SpecialistSearch {
            specialist_type: query.specialist_type.clone(),
            mode: query.mode.clone(),
            limit: 24,
            offset: 0,
        },
    )
    .await?;
    let specialists = results
        .into_iter()
        .map(|item| {
            let scope_label = match item.scope_flag.as_str() {
                "clinical" => "Clinical",
                "educator" => "Educator",
                "counsellor" | "counselor" => "Counsellor",
                "advisor" => "Advisor",
                _ => "Specialist",
            }
            .to_string();
            SpecialistCardView {
                id: item.id.to_string(),
                slug: item.slug,
                display_name: item.display_name,
                specialist_type: item.specialist_type,
                scope_label,
                headline: item.headline.unwrap_or_default(),
                languages: item.languages.join(", "),
                rating: if item.average_rating > 0.0 {
                    Some(format!("{:.1}", item.average_rating))
                } else {
                    None
                },
            }
        })
        .collect();
    render(SpecialistsPage {
        title: "Talk to a specialist".into(),
        description: "Find a specialist or trusted educator for a private consultation.".into(),
        specialist_type: query.specialist_type.unwrap_or_default(),
        mode: query.mode.unwrap_or_default(),
        specialists,
    })
}

async fn specialist_profile(
    State(state): State<AppState>,
    Path(specialist_slug): Path<String>,
) -> Result<Response, ApiError> {
    let results = crate::consultations::service::search_specialists(
        &state.pool,
        crate::consultations::dto::SpecialistSearch {
            specialist_type: None,
            mode: None,
            limit: 100,
            offset: 0,
        },
    )
    .await?;
    let item = results
        .into_iter()
        .find(|item| item.slug == specialist_slug)
        .ok_or(ApiError::NotFound)?;
    let scope_label = match item.scope_flag.as_str() {
        "clinical" => "Clinical",
        "educator" => "Educator",
        "counsellor" | "counselor" => "Counsellor",
        "advisor" => "Advisor",
        _ => "Specialist",
    }
    .to_string();
    let specialist = SpecialistCardView {
        id: item.id.to_string(),
        slug: item.slug,
        display_name: item.display_name,
        specialist_type: item.specialist_type,
        scope_label,
        headline: item.headline.unwrap_or_default(),
        languages: item.languages.join(", "),
        rating: if item.average_rating > 0.0 {
            Some(format!("{:.1}", item.average_rating))
        } else {
            None
        },
    };
    let service_rows = sqlx::query(
        "SELECT cs.id, cs.title, cs.mode::text AS mode, cs.duration_min, cs.price_ugx, cs.is_free
         FROM app.consult_services cs JOIN app.specialists s ON s.id = cs.specialist_id
         WHERE s.slug::text = $1 AND s.status = 'approved' AND s.deleted_at IS NULL AND cs.is_active
         ORDER BY cs.title",
    )
    .bind(&specialist.slug)
    .fetch_all(&state.pool)
    .await?;
    let services = service_rows
        .into_iter()
        .map(|row| {
            let free: bool = row.get("is_free");
            let price: i64 = row.get("price_ugx");
            let duration: i32 = row.get("duration_min");
            SpecialistServiceView {
                id: row.get::<uuid::Uuid, _>("id").to_string(),
                title: row.get("title"),
                mode: row.get("mode"),
                duration: format!("{} minutes", duration),
                price: if free {
                    "Free".into()
                } else {
                    format!("UGX {}", price)
                },
            }
        })
        .collect();
    let category_rows = sqlx::query(
        "SELECT c.id::text AS id, c.name
         FROM app.specialist_categories sc
         JOIN app.categories c ON c.id = sc.category_id
         WHERE sc.specialist_id = $1
           AND sc.approved_by IS NOT NULL
           AND c.is_active
           AND c.allows_consultation
         ORDER BY c.name",
    )
    .bind(item.id)
    .fetch_all(&state.pool)
    .await?;
    let categories = category_rows
        .into_iter()
        .map(|row| SpecialistCategoryView {
            id: row.get("id"),
            name: row.get("name"),
        })
        .collect();
    render(SpecialistProfilePage {
        title: specialist.display_name.clone(),
        description: "Specialist profile on Hygienic.".into(),
        specialist,
        services,
        categories,
    })
}

#[derive(Debug, Deserialize)]
struct SlotBrowseQuery {
    service_id: uuid::Uuid,
    category_id: Option<uuid::Uuid>,
    from: chrono::NaiveDate,
    to: chrono::NaiveDate,
}

async fn specialist_slots(
    State(state): State<AppState>,
    Path(specialist_id): Path<uuid::Uuid>,
    Query(query): Query<SlotBrowseQuery>,
) -> Result<Response, ApiError> {
    let rows = crate::consultations::service::slots(
        &state.pool,
        specialist_id,
        crate::consultations::dto::SlotQuery {
            service_id: query.service_id,
            category_id: query.category_id,
            from: query.from,
            to: query.to,
        },
    )
    .await?;
    let kampala = chrono::FixedOffset::east_opt(3 * 60 * 60).expect("valid Kampala offset");
    let slots = rows
        .into_iter()
        .map(|slot| SlotView {
            start_utc: slot.slot_start.to_rfc3339(),
            label: slot
                .slot_start
                .with_timezone(&kampala)
                .format("%a, %d %b · %H:%M")
                .to_string(),
        })
        .collect();
    let specialist_slug: String = sqlx::query_scalar("SELECT slug::text FROM app.specialists WHERE id = $1 AND status = 'approved' AND deleted_at IS NULL")
        .bind(specialist_id).fetch_optional(&state.pool).await?.ok_or(ApiError::NotFound)?;
    render(SlotGridPage {
        slots,
        specialist_id: specialist_id.to_string(),
        specialist_slug,
        service_id: query.service_id.to_string(),
        category_id: query
            .category_id
            .map(|id| id.to_string())
            .unwrap_or_default(),
        idempotency_key: uuid::Uuid::new_v4().to_string(),
    })
}

#[derive(Debug, Deserialize, Default)]
struct SignInQuery {
    email: Option<String>,
    next: Option<String>,
}
#[derive(Debug, Deserialize)]
struct SignInForm {
    email: String,
    next: Option<String>,
}
#[derive(Debug, Deserialize)]
struct VerifyForm {
    email: String,
    token: String,
    next: Option<String>,
}
#[derive(Debug, Deserialize)]
struct VerifyQuery {
    email: String,
    next: Option<String>,
}
#[derive(Debug, Deserialize)]
struct SupabaseSessionResponse {
    access_token: String,
    refresh_token: String,
    expires_in: u64,
}

async fn orders_page(
    State(state): State<AppState>,
    crate::http::extract::Authenticated(ctx): crate::http::extract::Authenticated,
) -> Result<Response, ApiError> {
    let user_id = ctx.user_id().ok_or(ApiError::Unauthorized)?;
    let mut tx = state.pool.begin().await?;
    let ctx = crate::db::rls::enrich_user_context(&mut tx, &ctx).await?;
    crate::db::rls::set_request_context(&mut tx, &ctx).await?;
    let rows = sqlx::query(
        "SELECT o.order_number, o.status, o.total_ugx, o.placed_at, v.name AS vendor_name
         FROM app.orders o JOIN app.vendors v ON v.id = o.vendor_id
         WHERE o.user_id = $1 ORDER BY o.placed_at DESC LIMIT 50",
    )
    .bind(user_id)
    .fetch_all(&mut *tx)
    .await?;
    tx.commit().await?;
    let kampala = chrono::FixedOffset::east_opt(3 * 60 * 60).expect("valid Kampala offset");
    let orders = rows
        .into_iter()
        .map(|row| {
            let number: String = row.get("order_number");
            let status: String = row.get("status");
            let placed: chrono::DateTime<chrono::Utc> = row.get("placed_at");
            OrderView {
                href: format!("/orders/{number}"),
                order_number: number,
                vendor_name: row.get("vendor_name"),
                status_label: crate::web::status::order_label(&status).into(),
                status_class: format!("status-{}", crate::web::status::order_status_class(&status)),
                total: format!("UGX {}", row.get::<i64, _>("total_ugx")),
                placed_at: placed
                    .with_timezone(&kampala)
                    .format("%d %b %Y · %H:%M")
                    .to_string(),
            }
        })
        .collect();
    let mut response = render(OrdersPage {
        title: "Your orders".into(),
        description: "Track orders placed through Hygienic.".into(),
        orders,
    })?;
    response
        .headers_mut()
        .insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    Ok(response)
}

async fn order_detail(
    State(state): State<AppState>,
    crate::http::extract::Authenticated(ctx): crate::http::extract::Authenticated,
    Path(order_number): Path<String>,
) -> Result<Response, ApiError> {
    let user_id = ctx.user_id().ok_or(ApiError::Unauthorized)?;
    let mut tx = state.pool.begin().await?;
    let ctx = crate::db::rls::enrich_user_context(&mut tx, &ctx).await?;
    crate::db::rls::set_request_context(&mut tx, &ctx).await?;
    let row = sqlx::query(
        "SELECT o.id, o.order_number, o.status, o.total_ugx, o.placed_at, o.address_snapshot, v.name AS vendor_name
         FROM app.orders o JOIN app.vendors v ON v.id = o.vendor_id
         WHERE o.order_number = $1 AND o.user_id = $2"
    ).bind(&order_number).bind(user_id).fetch_optional(&mut *tx).await?.ok_or(ApiError::NotFound)?;
    let order_id: uuid::Uuid = row.get("id");
    let items_rows = sqlx::query(
        "SELECT product_name, variant_label, qty, unit_price_ugx, line_total_ugx
         FROM app.order_items WHERE order_id = $1 ORDER BY product_name",
    )
    .bind(order_id)
    .fetch_all(&mut *tx)
    .await?;
    tx.commit().await?;
    let snapshot: serde_json::Value = row.get("address_snapshot");
    let get_snapshot = |key: &str| {
        snapshot
            .get(key)
            .and_then(serde_json::Value::as_str)
            .unwrap_or_default()
            .to_string()
    };
    let status: String = row.get("status");
    let placed: chrono::DateTime<chrono::Utc> = row.get("placed_at");
    let kampala = chrono::FixedOffset::east_opt(3 * 60 * 60).expect("valid Kampala offset");
    let items = items_rows
        .into_iter()
        .map(|item| OrderItemView {
            name: item.get("product_name"),
            variant: item.get("variant_label"),
            quantity: item.get::<i32, _>("qty").to_string(),
            unit_price: format!("UGX {}", item.get::<i64, _>("unit_price_ugx")),
            total: format!("UGX {}", item.get::<i64, _>("line_total_ugx")),
        })
        .collect();
    let mut response = render(OrderDetailPage {
        title: format!("Order {}", order_number),
        description: "Your Hygienic order details.".into(),
        order_number,
        vendor_name: row.get("vendor_name"),
        status_label: crate::web::status::order_label(&status).into(),
        status_class: format!("status-{}", crate::web::status::order_status_class(&status)),
        total: format!("UGX {}", row.get::<i64, _>("total_ugx")),
        placed_at: placed
            .with_timezone(&kampala)
            .format("%d %b %Y · %H:%M EAT")
            .to_string(),
        items,
        recipient_name: get_snapshot("recipient_name"),
        recipient_phone: get_snapshot("recipient_phone_e164"),
        landmark: get_snapshot("landmark"),
        street_detail: get_snapshot("street_detail"),
    })?;
    response
        .headers_mut()
        .insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    Ok(response)
}

async fn account(
    crate::http::extract::Authenticated(ctx): crate::http::extract::Authenticated,
) -> Result<Response, ApiError> {
    if ctx.user_id().is_none() {
        return Err(ApiError::Unauthorized);
    }
    let mut response = render(AccountPage {
        title: "Your account".into(),
        description: "Your private Hygienic account.".into(),
    })?;
    response
        .headers_mut()
        .insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    Ok(response)
}

#[derive(Debug, Deserialize)]
struct BookingForm {
    specialist_id: uuid::Uuid,
    service_id: uuid::Uuid,
    category_id: Option<uuid::Uuid>,
    scheduled_start: chrono::DateTime<chrono::Utc>,
    payment_method: String,
    reason: String,
    age_confirmed: Option<String>,
    guardian_user_id: Option<uuid::Uuid>,
    payer_phone: Option<String>,
    idempotency_key: String,
}

async fn create_booking(
    State(state): State<AppState>,
    Path(specialist_slug): Path<String>,
    crate::http::extract::OptionalAuth(optional): crate::http::extract::OptionalAuth,
    Form(form): Form<BookingForm>,
) -> Result<Response, ApiError> {
    let Some(ctx) = optional else {
        let next = format!("/consult/{specialist_slug}");
        let encoded = url::form_urlencoded::byte_serialize(next.as_bytes()).collect::<String>();
        return Ok(Redirect::to(&format!("/sign-in?next={encoded}")).into_response());
    };
    if form.idempotency_key.len() < 8
        || form.idempotency_key.len() > 128
        || !form
            .idempotency_key
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
    {
        return Err(ApiError::Validation(
            "Booking submission key is invalid. Reload the availability list.".into(),
        ));
    }
    let specialist_matches: bool = sqlx::query_scalar(
        "SELECT EXISTS(SELECT 1 FROM app.specialists WHERE id = $1 AND slug::text = $2 AND status = 'approved' AND deleted_at IS NULL)"
    ).bind(form.specialist_id).bind(&specialist_slug).fetch_one(&state.pool).await?;
    if !specialist_matches {
        return Err(ApiError::NotFound);
    }
    let payload = crate::consultations::dto::CreateBookingRequest {
        specialist_id: form.specialist_id,
        service_id: form.service_id,
        category_id: form.category_id,
        scheduled_start: form.scheduled_start,
        payment_method: form.payment_method,
        reason: form.reason,
        age_confirmed: form.age_confirmed.is_some(),
        guardian_user_id: form.guardian_user_id,
        payer_phone: form.payer_phone,
    };
    payload.validate()?;
    let hash =
        crate::db::idempotency::request_hash(&serde_json::to_vec(&payload).unwrap_or_default());
    let mut tx = state.pool.begin().await?;
    let ctx = crate::db::rls::enrich_user_context(&mut tx, &ctx).await?;
    crate::db::rls::set_request_context(&mut tx, &ctx).await?;
    if let Some(saved) =
        crate::db::idempotency::reserve(&mut tx, &ctx, &form.idempotency_key, &hash).await?
    {
        let booking: crate::consultations::dto::BookingCreatedDto =
            serde_json::from_value(saved)
                .map_err(|error| ApiError::Internal(anyhow::anyhow!(error)))?;
        tx.commit().await?;
        return Ok(Redirect::to(&format!("/bookings/{}", booking.booking_id)).into_response());
    }
    let booking =
        crate::consultations::service::create_booking(&mut tx, &state.cipher, &ctx, payload)
            .await?;
    crate::db::idempotency::store_response(
        &mut tx,
        &ctx,
        &form.idempotency_key,
        200,
        &serde_json::to_value(&booking)
            .map_err(|error| ApiError::Internal(anyhow::anyhow!(error)))?,
    )
    .await?;
    tx.commit().await?;
    Ok(Redirect::to(&format!("/bookings/{}", booking.booking_id)).into_response())
}

async fn bookings_page(
    State(state): State<AppState>,
    crate::http::extract::Authenticated(ctx): crate::http::extract::Authenticated,
) -> Result<Response, ApiError> {
    let mut tx = state.pool.begin().await?;
    let ctx = crate::db::rls::enrich_user_context(&mut tx, &ctx).await?;
    crate::db::rls::set_request_context(&mut tx, &ctx).await?;
    let bookings = crate::consultations::service::list_bookings(&mut tx).await?;
    tx.commit().await?;
    let kampala = chrono::FixedOffset::east_opt(3 * 60 * 60).expect("valid Kampala offset");
    let bookings = bookings
        .into_iter()
        .map(|booking| {
            let status = booking.status.as_str();
            let scheduled = booking
                .scheduled_start
                .map(|value| {
                    value
                        .with_timezone(&kampala)
                        .format("%a, %d %b %Y · %H:%M EAT")
                        .to_string()
                })
                .unwrap_or_else(|| "Time to be arranged".into());
            BookingView {
                id: booking.id.to_string(),
                booking_number: booking.booking_number,
                specialist_name: booking.specialist_name,
                service_title: booking.service_title,
                mode: booking.mode,
                status_label: crate::web::status::booking_label(status).into(),
                status_class: format!(
                    "status-{}",
                    crate::web::status::booking_status_class(status)
                ),
                scheduled,
                price: format!("UGX {}", booking.price_ugx),
                href: format!("/bookings/{}", booking.id),
            }
        })
        .collect();
    render_private(BookingsPage {
        title: "Your consultations".into(),
        description: "Your private consultation bookings.".into(),
        bookings,
    })
}

async fn load_booking_context(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    user_id: uuid::Uuid,
    booking_id: uuid::Uuid,
) -> Result<sqlx::postgres::PgRow, ApiError> {
    sqlx::query(
        "SELECT b.id, b.booking_number, b.client_user_id, s.user_id AS specialist_user_id,
                b.status::text AS status, b.mode::text AS mode, b.scheduled_start, b.price_ugx,
                s.display_name AS specialist_name, cs.title AS service_title
         FROM app.bookings b
         JOIN app.specialists s ON s.id = b.specialist_id
         JOIN app.consult_services cs ON cs.id = b.service_id
         WHERE b.id = $1 AND (b.client_user_id = $2 OR s.user_id = $2)",
    )
    .bind(booking_id)
    .bind(user_id)
    .fetch_optional(&mut **tx)
    .await?
    .ok_or(ApiError::NotFound)
}

async fn consult_room(
    State(state): State<AppState>,
    crate::http::extract::Authenticated(ctx): crate::http::extract::Authenticated,
    Path(booking_id): Path<uuid::Uuid>,
) -> Result<Response, ApiError> {
    let user_id = ctx.user_id().ok_or(ApiError::Unauthorized)?;
    let mut tx = state.pool.begin().await?;
    let ctx = crate::db::rls::enrich_user_context(&mut tx, &ctx).await?;
    crate::db::rls::set_request_context(&mut tx, &ctx).await?;
    let row = load_booking_context(&mut tx, user_id, booking_id).await?;
    let status: String = row.get("status");
    let messages = if matches!(status.as_str(), "confirmed" | "in_progress" | "completed") {
        crate::consultations::service::list_messages(&mut tx, &state.cipher, booking_id).await?
    } else {
        Vec::new()
    };
    tx.commit().await?;
    let kampala = chrono::FixedOffset::east_opt(3 * 60 * 60).expect("valid Kampala offset");
    let scheduled: Option<chrono::DateTime<chrono::Utc>> = row.get("scheduled_start");
    let viewer_is_specialist: bool = row.get::<uuid::Uuid, _>("specialist_user_id") == user_id;
    let messages: Vec<ConsultMessageView> = messages
        .into_iter()
        .map(|message| ConsultMessageView {
            sender_label: match (viewer_is_specialist, message.sender_role.as_str()) {
                (true, "specialist") | (false, "client") => "You".into(),
                (true, _) => "Client".into(),
                (false, _) => "Specialist".into(),
            },
            sent_at: message
                .created_at
                .with_timezone(&kampala)
                .format("%d %b · %H:%M")
                .to_string(),
            body: message.body,
        })
        .collect();
    let mut response = render(ConsultRoomPage {
        title: "Private consultation".into(),
        description: "Your private consultation room.".into(),
        booking_id: booking_id.to_string(),
        booking_number: row.get("booking_number"),
        specialist_name: row.get("specialist_name"),
        service_title: row.get("service_title"),
        mode: row.get("mode"),
        status_label: crate::web::status::booking_label(&status).into(),
        status_class: format!(
            "status-{}",
            crate::web::status::booking_status_class(&status)
        ),
        scheduled: scheduled
            .map(|value| {
                value
                    .with_timezone(&kampala)
                    .format("%a, %d %b %Y · %H:%M EAT")
                    .to_string()
            })
            .unwrap_or_else(|| "Time to be arranged".into()),
        price: format!("UGX {}", row.get::<i64, _>("price_ugx")),
        messages,
        can_message: matches!(status.as_str(), "confirmed" | "in_progress"),
        pending_payment: status == "pending_payment",
        completed: status == "completed",
    })?;
    response
        .headers_mut()
        .insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    response.headers_mut().insert(
        header::REFERRER_POLICY,
        HeaderValue::from_static("no-referrer"),
    );
    Ok(response)
}

async fn booking_messages(
    State(state): State<AppState>,
    crate::http::extract::Authenticated(ctx): crate::http::extract::Authenticated,
    Path(booking_id): Path<uuid::Uuid>,
) -> Result<Response, ApiError> {
    let user_id = ctx.user_id().ok_or(ApiError::Unauthorized)?;
    let mut tx = state.pool.begin().await?;
    let ctx = crate::db::rls::enrich_user_context(&mut tx, &ctx).await?;
    crate::db::rls::set_request_context(&mut tx, &ctx).await?;
    let row = load_booking_context(&mut tx, user_id, booking_id).await?;
    let status: String = row.get("status");
    let messages = if matches!(status.as_str(), "confirmed" | "in_progress" | "completed") {
        crate::consultations::service::list_messages(&mut tx, &state.cipher, booking_id).await?
    } else {
        Vec::new()
    };
    tx.commit().await?;
    let kampala = chrono::FixedOffset::east_opt(3 * 60 * 60).expect("valid Kampala offset");
    let viewer_is_specialist: bool = row.get::<uuid::Uuid, _>("specialist_user_id") == user_id;
    let messages = messages
        .into_iter()
        .map(|message| ConsultMessageView {
            sender_label: match (viewer_is_specialist, message.sender_role.as_str()) {
                (true, "specialist") | (false, "client") => "You".into(),
                (true, _) => "Client".into(),
                (false, _) => "Specialist".into(),
            },
            sent_at: message
                .created_at
                .with_timezone(&kampala)
                .format("%d %b · %H:%M")
                .to_string(),
            body: message.body,
        })
        .collect();
    let mut response = render(MessageListFragment { messages })?;
    response
        .headers_mut()
        .insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    response.headers_mut().insert(
        header::REFERRER_POLICY,
        HeaderValue::from_static("no-referrer"),
    );
    Ok(response)
}

#[derive(Debug, Deserialize)]
struct SendMessageForm {
    body: String,
}

async fn send_booking_message(
    State(state): State<AppState>,
    crate::http::extract::Authenticated(ctx): crate::http::extract::Authenticated,
    Path(booking_id): Path<uuid::Uuid>,
    headers: HeaderMap,
    Form(form): Form<SendMessageForm>,
) -> Result<Response, ApiError> {
    let payload = crate::consultations::dto::SendMessageRequest {
        body: form.body,
        attachment_key: None,
    };
    payload.validate()?;
    let mut tx = state.pool.begin().await?;
    let ctx = crate::db::rls::enrich_user_context(&mut tx, &ctx).await?;
    crate::db::rls::set_request_context(&mut tx, &ctx).await?;
    let message = crate::consultations::service::send_message(
        &mut tx,
        &state.cipher,
        &ctx,
        booking_id,
        payload,
    )
    .await?;
    tx.commit().await?;
    if headers.contains_key("hx-request") {
        let kampala = chrono::FixedOffset::east_opt(3 * 60 * 60).expect("valid Kampala offset");
        let item = ConsultMessageView {
            sender_label: "You".into(),
            sent_at: message
                .created_at
                .with_timezone(&kampala)
                .format("%d %b · %H:%M")
                .to_string(),
            body: message.body,
        };
        return render(MessageItemFragment { message: item });
    }
    Ok(Redirect::to(&format!("/bookings/{booking_id}")).into_response())
}

#[derive(Debug, Deserialize)]
struct ReviewBookingForm {
    rating: i16,
    body: Option<String>,
}

async fn review_booking(
    State(state): State<AppState>,
    crate::http::extract::Authenticated(ctx): crate::http::extract::Authenticated,
    Path(booking_id): Path<uuid::Uuid>,
    Form(form): Form<ReviewBookingForm>,
) -> Result<Response, ApiError> {
    let payload = crate::consultations::dto::ConsultReviewRequest {
        rating: form.rating,
        body: form.body,
    };
    payload.validate()?;
    let mut tx = state.pool.begin().await?;
    let ctx = crate::db::rls::enrich_user_context(&mut tx, &ctx).await?;
    crate::db::rls::set_request_context(&mut tx, &ctx).await?;
    crate::consultations::service::review(&mut tx, &ctx, booking_id, payload).await?;
    tx.commit().await?;
    Ok(Redirect::to(&format!("/bookings/{booking_id}")).into_response())
}

async fn booking_status(
    State(state): State<AppState>,
    crate::http::extract::Authenticated(ctx): crate::http::extract::Authenticated,
    Path(booking_id): Path<uuid::Uuid>,
) -> Result<Response, ApiError> {
    let user_id = ctx.user_id().ok_or(ApiError::Unauthorized)?;
    let mut tx = state.pool.begin().await?;
    let ctx = crate::db::rls::enrich_user_context(&mut tx, &ctx).await?;
    crate::db::rls::set_request_context(&mut tx, &ctx).await?;
    let row = load_booking_context(&mut tx, user_id, booking_id).await?;
    tx.commit().await?;
    let status: String = row.get("status");
    let (label, detail, terminal) = match status.as_str() {
        "confirmed" => (
            "Confirmed".to_string(),
            "Your consultation is confirmed.".to_string(),
            true,
        ),
        "in_progress" => (
            "In progress".to_string(),
            "Your consultation is in progress.".to_string(),
            true,
        ),
        "completed" => (
            "Completed".to_string(),
            "This consultation is complete.".to_string(),
            true,
        ),
        "failed" => (
            "Payment did not go through".to_string(),
            "The payment was not completed.".to_string(),
            true,
        ),
        "cancelled" => (
            "Cancelled".to_string(),
            "This booking is no longer active.".to_string(),
            true,
        ),
        _ => (
            "Waiting for your payment".to_string(),
            "We are waiting for a verified payment result.".to_string(),
            false,
        ),
    };
    let mut response = render(BookingStatusFragment {
        booking_id: booking_id.to_string(),
        label,
        detail,
        terminal,
    })?;
    response
        .headers_mut()
        .insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    Ok(response)
}

async fn sign_in(Query(query): Query<SignInQuery>) -> Result<Response, ApiError> {
    render_private(SignInPage {
        title: "Sign in".into(),
        description: "Sign in securely to your Hygienic account.".into(),
        email: query.email.unwrap_or_default(),
        next: safe_next(query.next.as_deref()),
        message: String::new(),
    })
}

async fn request_email_code(
    State(state): State<AppState>,
    Form(form): Form<SignInForm>,
) -> Result<Response, ApiError> {
    let email = form.email.trim().to_lowercase();
    let next = safe_next(form.next.as_deref());
    if email.len() > 254 || !email.contains('@') || email.chars().any(char::is_whitespace) {
        return render(SignInPage {
            title: "Sign in".into(),
            description: "Sign in securely to your Hygienic account.".into(),
            email,
            next,
            message: "Enter a valid email address.".into(),
        });
    }
    let anon_key = match std::env::var("SUPABASE_ANON_KEY") {
        Ok(value) if !value.trim().is_empty() => value,
        _ => {
            return Ok((
                StatusCode::SERVICE_UNAVAILABLE,
                Html("Sign-in is not configured yet. Please try again later."),
            )
                .into_response())
        }
    };
    let endpoint = format!(
        "{}/auth/v1/otp",
        state
            .settings
            .auth
            .supabase_url
            .as_str()
            .trim_end_matches('/')
    );
    let result = reqwest::Client::new()
        .post(endpoint)
        .header("apikey", anon_key)
        .json(&serde_json::json!({ "email": email, "create_user": true }))
        .timeout(std::time::Duration::from_secs(10))
        .send()
        .await;
    if !matches!(result, Ok(ref response) if response.status().is_success()) {
        return render(SignInPage {
            title: "Sign in".into(),
            description: "Sign in securely to your Hygienic account.".into(),
            email,
            next,
            message: "We could not send a sign-in code. Check the address and try again.".into(),
        });
    }
    let email_q = url::form_urlencoded::byte_serialize(email.as_bytes()).collect::<String>();
    let next_q = url::form_urlencoded::byte_serialize(next.as_bytes()).collect::<String>();
    Ok(Redirect::to(&format!("/verify?email={email_q}&next={next_q}")).into_response())
}

async fn verify_code_page(Query(query): Query<VerifyQuery>) -> Result<Response, ApiError> {
    render_private(VerifyPage {
        title: "Verify your email".into(),
        description: "Enter the one-time code sent to your email.".into(),
        email: query.email,
        next: safe_next(query.next.as_deref()),
        message: String::new(),
    })
}

async fn verify_email_code(
    State(state): State<AppState>,
    Form(form): Form<VerifyForm>,
) -> Result<Response, ApiError> {
    let anon_key = match std::env::var("SUPABASE_ANON_KEY") {
        Ok(value) if !value.trim().is_empty() => value,
        _ => {
            return Ok((
                StatusCode::SERVICE_UNAVAILABLE,
                Html("Sign-in is not configured yet. Please try again later."),
            )
                .into_response())
        }
    };
    let endpoint = format!(
        "{}/auth/v1/verify",
        state
            .settings
            .auth
            .supabase_url
            .as_str()
            .trim_end_matches('/')
    );
    let result = reqwest::Client::new()
        .post(endpoint)
        .header("apikey", anon_key)
        .json(&serde_json::json!({ "email": form.email.trim(), "token": form.token.trim(), "type": "email" }))
        .timeout(std::time::Duration::from_secs(10))
        .send().await;
    let session = match result {
        Ok(response) if response.status().is_success() => {
            response.json::<SupabaseSessionResponse>().await.ok()
        }
        _ => None,
    };
    let Some(session) = session else {
        return render(VerifyPage {
            title: "Verify your email".into(),
            description: "Enter the one-time code sent to your email.".into(),
            email: form.email,
            next: safe_next(form.next.as_deref()),
            message: "That code could not be verified. Check it and try again.".into(),
        });
    };
    let secure = if state.settings.app.env == "production" {
        "; Secure"
    } else {
        ""
    };
    let access_age = session.expires_in.clamp(60, 3600);
    let csrf_key =
        crate::csrf::key_from_env().map_err(|error| ApiError::Internal(anyhow::anyhow!(error)))?;
    let (csrf, csrf_signature) = crate::csrf::issue(&csrf_key);
    let mut response = Redirect::to(&safe_next(form.next.as_deref())).into_response();
    for cookie in [
        format!(
            "hyg_at={}; HttpOnly; SameSite=Lax; Path=/; Max-Age={}{}",
            session.access_token, access_age, secure
        ),
        format!(
            "hyg_rt={}; HttpOnly; SameSite=Lax; Path=/; Max-Age=2592000{}",
            session.refresh_token, secure
        ),
        format!(
            "hyg_csrf={}; SameSite=Lax; Path=/; Max-Age=2592000{}",
            csrf, secure
        ),
        format!(
            "hyg_csrf_sig={}; SameSite=Lax; Path=/; Max-Age=2592000{}",
            csrf_signature, secure
        ),
    ] {
        let value = HeaderValue::from_str(&cookie)
            .map_err(|error| ApiError::Internal(anyhow::anyhow!(error)))?;
        response.headers_mut().append(header::SET_COOKIE, value);
    }
    Ok(response)
}

async fn refresh_session(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Response, ApiError> {
    let refresh_token = header_cookie(&headers, "hyg_rt").ok_or(ApiError::Unauthorized)?;
    let csrf_cookie = header_cookie(&headers, "hyg_csrf").ok_or(ApiError::Unauthorized)?;
    let csrf_header = headers
        .get("x-csrf-token")
        .and_then(|value| value.to_str().ok());
    let csrf_key = crate::csrf::key_from_env().map_err(|_| ApiError::Forbidden)?;
    let csrf_matches =
        csrf_header.is_some_and(|value| crate::csrf::verify(&csrf_key, &csrf_cookie, value));
    let expected_origin = state.settings.app.base_url.origin().ascii_serialization();
    let origin_matches = headers
        .get(header::ORIGIN)
        .and_then(|value| value.to_str().ok())
        == Some(expected_origin.as_str());
    if !csrf_matches || !origin_matches {
        return Err(ApiError::Forbidden);
    }
    let anon_key = std::env::var("SUPABASE_ANON_KEY").map_err(|_| ApiError::Unauthorized)?;
    let endpoint = format!(
        "{}/auth/v1/token?grant_type=refresh_token",
        state
            .settings
            .auth
            .supabase_url
            .as_str()
            .trim_end_matches('/')
    );
    let response = reqwest::Client::new()
        .post(endpoint)
        .header("apikey", anon_key)
        .json(&serde_json::json!({ "refresh_token": refresh_token }))
        .timeout(std::time::Duration::from_secs(10))
        .send()
        .await
        .map_err(|_| ApiError::Unauthorized)?;
    if !response.status().is_success() {
        return Err(ApiError::Unauthorized);
    }
    let session = response
        .json::<SupabaseSessionResponse>()
        .await
        .map_err(|_| ApiError::Unauthorized)?;
    let secure = if state.settings.app.env == "production" {
        "; Secure"
    } else {
        ""
    };
    let access_age = session.expires_in.clamp(60, 3600);
    let mut result = StatusCode::NO_CONTENT.into_response();
    for cookie in [
        format!(
            "hyg_at={}; HttpOnly; SameSite=Lax; Path=/; Max-Age={}{}",
            session.access_token, access_age, secure
        ),
        format!(
            "hyg_rt={}; HttpOnly; SameSite=Lax; Path=/; Max-Age=2592000{}",
            session.refresh_token, secure
        ),
    ] {
        let value = HeaderValue::from_str(&cookie)
            .map_err(|error| ApiError::Internal(anyhow::anyhow!(error)))?;
        result.headers_mut().append(header::SET_COOKIE, value);
    }
    Ok(result)
}

fn header_cookie(headers: &HeaderMap, name: &str) -> Option<String> {
    headers
        .get(header::COOKIE)?
        .to_str()
        .ok()?
        .split(';')
        .find_map(|pair| {
            let (key, value) = pair.trim().split_once('=')?;
            (key == name && !value.is_empty()).then(|| value.to_string())
        })
}

async fn sign_out(
    crate::http::extract::Authenticated(_ctx): crate::http::extract::Authenticated,
    State(state): State<AppState>,
) -> Response {
    let secure = if state.settings.app.env == "production" {
        "; Secure"
    } else {
        ""
    };
    let mut response = Redirect::to("/").into_response();
    for name in ["hyg_at", "hyg_rt", "hyg_csrf", "hyg_csrf_sig"] {
        if let Ok(value) = HeaderValue::from_str(&format!(
            "{name}=; HttpOnly; SameSite=Lax; Path=/; Max-Age=0{secure}"
        )) {
            response.headers_mut().append(header::SET_COOKIE, value);
        }
    }
    response
}

fn safe_next(value: Option<&str>) -> String {
    match value {
        Some(path)
            if path.starts_with('/')
                && !path.starts_with("//")
                && !path.contains('\\')
                && path.chars().all(|c| c.is_ascii_graphic()) =>
        {
            path.to_string()
        }
        _ => "/account".into(),
    }
}

#[derive(Debug, Deserialize)]
struct AddressForm {
    zone_id: uuid::Uuid,
    label: String,
    recipient_name: String,
    phone: String,
    landmark: String,
    street_detail: Option<String>,
}
#[derive(Debug, Deserialize)]
struct AddressSelectionForm {
    address_id: uuid::Uuid,
    payment_method: String,
}

async fn checkout_address(
    State(state): State<AppState>,
    crate::http::extract::OptionalAuth(optional): crate::http::extract::OptionalAuth,
) -> Result<Response, ApiError> {
    let Some(ctx) = optional else {
        return render(MessagePage {
            title: "Delivery address".into(),
            description: "Choose where your order should be delivered.".into(),
            heading: "Sign in to continue".into(),
            message: "Your saved delivery addresses are private to your account.".into(),
            action_href: "/sign-in?next=%2Fcheckout%2Faddress".into(),
            action_label: "Sign in".into(),
        });
    };
    let user_id = ctx.user_id().ok_or(ApiError::Unauthorized)?;
    let mut tx = state.pool.begin().await?;
    let ctx = crate::db::rls::enrich_user_context(&mut tx, &ctx).await?;
    crate::db::rls::set_request_context(&mut tx, &ctx).await?;
    let address_rows = sqlx::query(
        "SELECT a.id, a.label, a.recipient_name, a.recipient_phone_e164, a.landmark,
                COALESCE(a.street_detail, '') AS street_detail, a.is_default,
                z.name AS zone_name, z.division::text AS division
         FROM app.addresses a JOIN app.delivery_zones z ON z.id = a.zone_id
         WHERE a.user_id = $1 AND z.is_active ORDER BY a.is_default DESC, a.created_at DESC",
    )
    .bind(user_id)
    .fetch_all(&mut *tx)
    .await?;
    let addresses = address_rows
        .into_iter()
        .map(|row| AddressView {
            id: row.get::<uuid::Uuid, _>("id").to_string(),
            label: row.get("label"),
            recipient_name: row.get("recipient_name"),
            phone: row.get("recipient_phone_e164"),
            landmark: row.get("landmark"),
            street_detail: row.get("street_detail"),
            zone_name: row.get("zone_name"),
            division: row.get("division"),
            is_default: row.get("is_default"),
        })
        .collect();
    let zone_rows = sqlx::query(
        "SELECT id, name, division::text AS division, fee_ugx, cod_allowed
         FROM app.delivery_zones WHERE is_active ORDER BY division, name",
    )
    .fetch_all(&mut *tx)
    .await?;
    let zones = zone_rows
        .into_iter()
        .map(|row| DeliveryZoneView {
            id: row.get::<uuid::Uuid, _>("id").to_string(),
            name: row.get("name"),
            division: row.get("division"),
            fee: format!("UGX {}", row.get::<i64, _>("fee_ugx")),
            cod_allowed: row.get("cod_allowed"),
        })
        .collect();
    tx.commit().await?;
    let mut response = render(AddressPage {
        title: "Delivery address".into(),
        description: "Choose a delivery address for your Hygienic order.".into(),
        addresses,
        zones,
        message: String::new(),
    })?;
    response
        .headers_mut()
        .insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    Ok(response)
}

async fn save_checkout_address(
    State(state): State<AppState>,
    crate::http::extract::Authenticated(ctx): crate::http::extract::Authenticated,
    Form(form): Form<AddressForm>,
) -> Result<Response, ApiError> {
    let label = form.label.trim();
    let recipient = form.recipient_name.trim();
    let landmark = form.landmark.trim();
    let street = form
        .street_detail
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty());
    if !(1..=40).contains(&label.len())
        || !(1..=80).contains(&recipient.len())
        || !(3..=300).contains(&landmark.len())
        || street.is_some_and(|value| value.len() > 300)
    {
        return Err(ApiError::Validation(
            "Check the address fields and try again.".into(),
        ));
    }
    let phone = crate::phone::normalise_ug(&form.phone)?;
    let user_id = ctx.user_id().ok_or(ApiError::Unauthorized)?;
    let mut tx = state.pool.begin().await?;
    let ctx = crate::db::rls::enrich_user_context(&mut tx, &ctx).await?;
    crate::db::rls::set_request_context(&mut tx, &ctx).await?;
    let zone_exists: bool = sqlx::query_scalar(
        "SELECT EXISTS(SELECT 1 FROM app.delivery_zones WHERE id = $1 AND is_active)",
    )
    .bind(form.zone_id)
    .fetch_one(&mut *tx)
    .await?;
    if !zone_exists {
        return Err(ApiError::Validation(
            "Choose an active delivery area.".into(),
        ));
    }
    let has_address: bool =
        sqlx::query_scalar("SELECT EXISTS(SELECT 1 FROM app.addresses WHERE user_id = $1)")
            .bind(user_id)
            .fetch_one(&mut *tx)
            .await?;
    sqlx::query(
        "INSERT INTO app.addresses (user_id, zone_id, label, recipient_name, recipient_phone_e164, landmark, street_detail, is_default)
         VALUES ($1,$2,$3,$4,$5,$6,$7,$8)"
    ).bind(user_id).bind(form.zone_id).bind(label).bind(recipient).bind(phone).bind(landmark)
     .bind(street).bind(!has_address).execute(&mut *tx).await?;
    tx.commit().await?;
    Ok(Redirect::to("/checkout/address").into_response())
}

async fn create_checkout_quote(
    State(state): State<AppState>,
    crate::http::extract::Authenticated(ctx): crate::http::extract::Authenticated,
    Form(form): Form<AddressSelectionForm>,
) -> Result<Response, ApiError> {
    let payment_method = match form.payment_method.as_str() {
        "mtn_momo" => crate::quote::dto::PaymentMethod::MtnMomo,
        "airtel_money" => crate::quote::dto::PaymentMethod::AirtelMoney,
        "cash_on_delivery" => crate::quote::dto::PaymentMethod::CashOnDelivery,
        _ => {
            return Err(ApiError::Validation(
                "Choose a supported payment method.".into(),
            ))
        }
    };
    let key = uuid::Uuid::new_v4().to_string();
    let result = crate::quote::create_quote(
        State(state),
        crate::http::extract::Authenticated(ctx),
        crate::http::extract::IdempotencyKey(Some(key)),
        Json(crate::quote::dto::CreateQuoteRequest {
            address_id: form.address_id,
            payment_method,
        }),
    )
    .await?;
    Ok(Redirect::to(&format!(
        "/checkout/review?quote_id={}",
        result.0.data.quote_id
    ))
    .into_response())
}

#[derive(Debug, Deserialize)]
struct CartItemForm {
    variant_id: uuid::Uuid,
    qty: i32,
    next: Option<String>,
}

#[derive(Debug, Deserialize)]
struct ReviewQuery {
    quote_id: uuid::Uuid,
    refreshed: Option<bool>,
}
#[derive(Debug, Deserialize)]
struct ConfirmQuoteForm {
    quote_id: uuid::Uuid,
}
#[derive(Debug, Deserialize)]
struct PlaceOrderForm {
    quote_id: uuid::Uuid,
    payer_phone: String,
    discreet_packaging: Option<String>,
    customer_note: Option<String>,
    idempotency_key: String,
}

async fn checkout_review(
    State(state): State<AppState>,
    crate::http::extract::Authenticated(ctx): crate::http::extract::Authenticated,
    Query(query): Query<ReviewQuery>,
) -> Result<Response, ApiError> {
    let user_id = ctx.user_id().ok_or(ApiError::Unauthorized)?;
    let mut tx = state.pool.begin().await?;
    let ctx = crate::db::rls::enrich_user_context(&mut tx, &ctx).await?;
    crate::db::rls::set_request_context(&mut tx, &ctx).await?;
    let row = sqlx::query(
        "SELECT id, address_id, lines, per_vendor, grand_total_ugx, payment_method, requires_human_confirmation, status, expires_at
         FROM app.quotes WHERE id = $1 AND user_id = $2"
    ).bind(query.quote_id).bind(user_id).fetch_optional(&mut *tx).await?.ok_or(ApiError::NotFound)?;
    let expiry: chrono::DateTime<chrono::Utc> = row.get("expires_at");
    let quote_status: String = row.get("status");
    let address_id: uuid::Uuid = row.get("address_id");
    let payment_method: String = row.get("payment_method");
    tx.commit().await?;

    if expiry <= chrono::Utc::now() || quote_status == "expired" {
        let payment_method = match payment_method.as_str() {
            "mtn_momo" => crate::quote::dto::PaymentMethod::MtnMomo,
            "airtel_money" => crate::quote::dto::PaymentMethod::AirtelMoney,
            "cash_on_delivery" => crate::quote::dto::PaymentMethod::CashOnDelivery,
            _ => return Err(ApiError::Validation("The previous payment method is no longer supported. Return to checkout and choose another method.".into())),
        };
        let refreshed = crate::quote::create_quote(
            State(state.clone()),
            crate::http::extract::Authenticated(ctx),
            crate::http::extract::IdempotencyKey(Some(uuid::Uuid::new_v4().to_string())),
            Json(crate::quote::dto::CreateQuoteRequest {
                address_id,
                payment_method,
            }),
        )
        .await?;
        return Ok(Redirect::to(&format!(
            "/checkout/review?quote_id={}&refreshed=true",
            refreshed.0.data.quote_id
        ))
        .into_response());
    }

    let lines: Vec<crate::quote::dto::QuoteLine> = serde_json::from_value(row.get("lines"))
        .map_err(|error| ApiError::Internal(anyhow::anyhow!(error)))?;
    let vendors: Vec<crate::quote::dto::QuoteVendorTotal> =
        serde_json::from_value(row.get("per_vendor"))
            .map_err(|error| ApiError::Internal(anyhow::anyhow!(error)))?;
    let kampala = chrono::FixedOffset::east_opt(3 * 60 * 60).expect("valid Kampala offset");
    let payment_label = match payment_method.as_str() {
        "mtn_momo" => "MTN Mobile Money",
        "airtel_money" => "Airtel Money",
        "cash_on_delivery" => "Cash on delivery",
        _ => "Selected payment method",
    }
    .to_string();
    let lines = lines
        .into_iter()
        .map(|line| ReviewLineView {
            name: line.product_name,
            variant: line.variant_label,
            quantity: line.qty.to_string(),
            line_total: format!("UGX {}", line.line_total_ugx),
        })
        .collect();
    let vendors = vendors
        .into_iter()
        .map(|vendor| ReviewVendorView {
            name: vendor.vendor_name,
            subtotal: format!("UGX {}", vendor.subtotal_ugx),
            delivery: format!("UGX {}", vendor.delivery_fee_ugx),
            total: format!("UGX {}", vendor.total_ugx),
        })
        .collect();
    let mut response = render(ReviewPage {
        title: "Review your order".into(),
        description: "Check your order details before confirming.".into(),
        message: if query.refreshed.unwrap_or(false) {
            "Your earlier quote expired. We refreshed prices and availability; review the updated total before confirming.".into()
        } else {
            String::new()
        },
        quote_id: query.quote_id.to_string(),
        expires_at: expiry
            .with_timezone(&kampala)
            .format("%a, %d %b %Y · %H:%M EAT")
            .to_string(),
        lines,
        vendors,
        grand_total: format!("UGX {}", row.get::<i64, _>("grand_total_ugx")),
        payment_method: payment_label,
        requires_confirmation: row.get("requires_human_confirmation"),
        confirmed: row.get::<String, _>("status") == "confirmed",
        idempotency_key: uuid::Uuid::new_v4().to_string(),
    })?;
    response
        .headers_mut()
        .insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    Ok(response)
}

async fn refresh_expired_quote(
    state: &AppState,
    ctx: &crate::auth::context::RequestContext,
    quote_id: uuid::Uuid,
) -> Result<Option<uuid::Uuid>, ApiError> {
    let user_id = ctx.user_id().ok_or(ApiError::Unauthorized)?;
    let mut tx = state.pool.begin().await?;
    let ctx = crate::db::rls::enrich_user_context(&mut tx, ctx).await?;
    crate::db::rls::set_request_context(&mut tx, &ctx).await?;
    let row = sqlx::query(
        "SELECT address_id, payment_method, status, expires_at
         FROM app.quotes WHERE id = $1 AND user_id = $2",
    )
    .bind(quote_id)
    .bind(user_id)
    .fetch_optional(&mut *tx)
    .await?
    .ok_or(ApiError::NotFound)?;
    let address_id: uuid::Uuid = row.get("address_id");
    let payment_method: String = row.get("payment_method");
    let status: String = row.get("status");
    let expires_at: chrono::DateTime<chrono::Utc> = row.get("expires_at");
    tx.commit().await?;

    if expires_at > chrono::Utc::now() && status != "expired" {
        return Ok(None);
    }

    let payment_method = match payment_method.as_str() {
        "mtn_momo" => crate::quote::dto::PaymentMethod::MtnMomo,
        "airtel_money" => crate::quote::dto::PaymentMethod::AirtelMoney,
        "cash_on_delivery" => crate::quote::dto::PaymentMethod::CashOnDelivery,
        _ => return Err(ApiError::Validation("The previous payment method is no longer supported. Return to checkout and choose another method.".into())),
    };
    let refreshed = crate::quote::create_quote(
        State(state.clone()),
        crate::http::extract::Authenticated(ctx),
        crate::http::extract::IdempotencyKey(Some(uuid::Uuid::new_v4().to_string())),
        Json(crate::quote::dto::CreateQuoteRequest {
            address_id,
            payment_method,
        }),
    )
    .await?;
    Ok(Some(refreshed.0.data.quote_id))
}

async fn confirm_checkout_quote(
    State(state): State<AppState>,
    crate::http::extract::Authenticated(ctx): crate::http::extract::Authenticated,
    Form(form): Form<ConfirmQuoteForm>,
) -> Result<Response, ApiError> {
    if let Some(quote_id) = refresh_expired_quote(&state, &ctx, form.quote_id).await? {
        return Ok(Redirect::to(&format!(
            "/checkout/review?quote_id={quote_id}&refreshed=true"
        ))
        .into_response());
    }
    let _ = crate::quote::confirm_quote(
        State(state),
        crate::http::extract::Authenticated(ctx),
        Path(form.quote_id),
    )
    .await?;
    Ok(Redirect::to(&format!("/checkout/review?quote_id={}", form.quote_id)).into_response())
}

async fn order_payment_status(
    State(state): State<AppState>,
    crate::http::extract::Authenticated(ctx): crate::http::extract::Authenticated,
    Path(order_id): Path<uuid::Uuid>,
) -> Result<Response, ApiError> {
    let user_id = ctx.user_id().ok_or(ApiError::Unauthorized)?;
    let mut tx = state.pool.begin().await?;
    let ctx = crate::db::rls::enrich_user_context(&mut tx, &ctx).await?;
    crate::db::rls::set_request_context(&mut tx, &ctx).await?;
    let row = sqlx::query(
        "SELECT o.status AS order_status, p.status AS payment_status
         FROM app.orders o LEFT JOIN app.payments p ON p.order_id = o.id
         WHERE o.id = $1 AND o.user_id = $2",
    )
    .bind(order_id)
    .bind(user_id)
    .fetch_optional(&mut *tx)
    .await?
    .ok_or(ApiError::NotFound)?;
    tx.commit().await?;
    let order_status: String = row.get("order_status");
    let payment_status: Option<String> = row.get("payment_status");
    let (label, detail, terminal) = match order_status.as_str() {
        "paid" => (
            "Payment confirmed".to_string(),
            "The payment provider has verified this payment.".to_string(),
            true,
        ),
        "cod_confirmed" => (
            "Confirmed, pay on delivery".to_string(),
            "The shop has confirmed your cash-on-delivery order.".to_string(),
            true,
        ),
        "failed" => (
            "Payment did not go through".to_string(),
            "The payment was not completed. Contact the shop before trying again.".to_string(),
            true,
        ),
        "cancelled" => (
            "Cancelled".to_string(),
            "This order is no longer active.".to_string(),
            true,
        ),
        "refunded" => (
            "Refunded".to_string(),
            "The refund has been recorded.".to_string(),
            true,
        ),
        _ => {
            let status = payment_status.as_deref().unwrap_or("pending");
            let terminal = matches!(status, "failed" | "expired" | "refunded");
            let label = if status == "succeeded" {
                "Payment result received".to_string()
            } else {
                crate::web::status::payment_label(status).to_string()
            };
            let detail = if status == "failed" || status == "expired" {
                "The payment attempt did not complete.".to_string()
            } else if status == "succeeded" {
                "The verified result is being applied to the order.".to_string()
            } else {
                "We are waiting for a verified payment result from the provider.".to_string()
            };
            (label, detail, terminal)
        }
    };
    let mut response = render(PaymentStatusFragment {
        order_id: order_id.to_string(),
        label,
        detail,
        terminal,
    })?;
    response
        .headers_mut()
        .insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    Ok(response)
}

async fn place_checkout_order(
    State(state): State<AppState>,
    crate::http::extract::Authenticated(ctx): crate::http::extract::Authenticated,
    Form(form): Form<PlaceOrderForm>,
) -> Result<Response, ApiError> {
    if let Some(quote_id) = refresh_expired_quote(&state, &ctx, form.quote_id).await? {
        return Ok(Redirect::to(&format!(
            "/checkout/review?quote_id={quote_id}&refreshed=true"
        ))
        .into_response());
    }
    let payer_phone_e164 = crate::phone::normalise_ug(&form.payer_phone)?;
    let payer_masked = mask_payer_phone(&payer_phone_e164);
    if form.idempotency_key.len() < 8 || form.idempotency_key.len() > 128 {
        return Err(ApiError::Validation(
            "Checkout submission key is invalid. Reload the review page.".into(),
        ));
    }
    let result = crate::checkout::checkout(
        State(state),
        crate::http::extract::Authenticated(ctx),
        crate::http::extract::IdempotencyKey(Some(form.idempotency_key)),
        Json(crate::checkout::dto::CheckoutRequest {
            quote_id: form.quote_id,
            customer_note: form.customer_note,
            discreet_packaging: form.discreet_packaging.is_some(),
            payer_phone_e164,
        }),
    )
    .await?;
    let checkout = result.0.data;
    let orders = checkout
        .orders
        .into_iter()
        .filter_map(|order| {
            let payment = checkout
                .payments
                .iter()
                .find(|payment| payment.order_id == order.order_id)?;
            let provider = match payment.provider.as_str() {
                "mtn_momo" => "MTN Mobile Money",
                "airtel_money" => "Airtel Money",
                "cash" => "Cash on delivery",
                _ => "Payment provider",
            }
            .to_string();
            let status_label = if payment.provider == "cash" {
                "Cash on delivery selected · awaiting shop confirmation".to_string()
            } else {
                crate::web::status::payment_label(&payment.status).to_string()
            };
            Some(PendingOrderView {
                order_id: order.order_id.to_string(),
                order_number: order.order_number,
                amount: format!("UGX {}", payment.amount_ugx),
                provider,
                reference: payment.our_ref.clone(),
                payer_masked: if payment.provider == "cash" {
                    String::new()
                } else {
                    payer_masked.clone()
                },
                status_label,
            })
        })
        .collect();
    let mut response = render(PaymentPendingPage {
        title: "Order payment".into(),
        description: "Your order is waiting for payment confirmation.".into(),
        orders,
    })?;
    response
        .headers_mut()
        .insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    Ok(response)
}

async fn cart_page(
    State(state): State<AppState>,
    crate::http::extract::OptionalAuth(optional): crate::http::extract::OptionalAuth,
) -> Result<Response, ApiError> {
    let Some(ctx) = optional else {
        return render(MessagePage {
            title: "Your cart".into(),
            description: "Your Hygienic cart.".into(),
            heading: "Sign in to view your cart".into(),
            message: "Your cart is linked to your private account.".into(),
            action_href: "/sign-in?next=%2Fcart".into(),
            action_label: "Sign in".into(),
        });
    };
    let mut tx = state.pool.begin().await?;
    let ctx = crate::db::rls::enrich_user_context(&mut tx, &ctx).await?;
    crate::db::rls::set_request_context(&mut tx, &ctx).await?;
    let cart_id = crate::cart::repo::get_or_create_cart(&mut tx, &ctx).await?;
    let cart = crate::cart::repo::cart_detail(&mut tx, cart_id).await?;
    tx.commit().await?;
    let storage = format!(
        "{}/storage/v1/object/public/product-media/",
        state
            .settings
            .auth
            .supabase_url
            .as_str()
            .trim_end_matches('/')
    );
    let items: Vec<CartItemView> = cart
        .items
        .into_iter()
        .map(|item| {
            let unavailable = item.available_qty <= 0 || item.qty > item.available_qty;
            CartItemView {
                variant_id: item.variant_id.to_string(),
                product_name: item.product_name,
                variant_label: item.variant_label,
                unit_price: format!("UGX {}", item.price_ugx),
                quantity: item.qty,
                line_total: format!("UGX {}", item.line_total_ugx),
                available_qty: item.available_qty,
                image_url: item
                    .image_key
                    .map(|key| format!("{storage}{key}"))
                    .unwrap_or_default(),
                unavailable,
            }
        })
        .collect();
    let has_unavailable_items = items.iter().any(|item| item.unavailable);
    let mut response = render(CartPage {
        title: "Your cart".into(),
        description: "Review your Hygienic cart.".into(),
        items,
        subtotal: format!("UGX {}", cart.subtotal_ugx),
        has_unavailable_items,
    })?;
    response
        .headers_mut()
        .insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    Ok(response)
}

async fn add_cart_item(
    State(state): State<AppState>,
    crate::http::extract::OptionalAuth(optional): crate::http::extract::OptionalAuth,
    headers: HeaderMap,
    Form(form): Form<CartItemForm>,
) -> Result<Response, ApiError> {
    let Some(ctx) = optional else {
        let next = safe_next(form.next.as_deref());
        let encoded = url::form_urlencoded::byte_serialize(next.as_bytes()).collect::<String>();
        return Ok(Redirect::to(&format!("/sign-in?next={encoded}")).into_response());
    };
    if !(1..=50).contains(&form.qty) {
        return Err(ApiError::Validation(
            "Quantity must be between 1 and 50.".into(),
        ));
    }
    let mut tx = state.pool.begin().await?;
    let ctx = crate::db::rls::enrich_user_context(&mut tx, &ctx).await?;
    crate::db::rls::set_request_context(&mut tx, &ctx).await?;
    let cart_id = crate::cart::repo::get_or_create_cart(&mut tx, &ctx).await?;
    crate::cart::repo::upsert_item(&mut tx, cart_id, form.variant_id, form.qty).await?;
    tx.commit().await?;
    Ok(cart_change_response(&headers))
}

async fn remove_cart_item(
    State(state): State<AppState>,
    crate::http::extract::Authenticated(ctx): crate::http::extract::Authenticated,
    headers: HeaderMap,
    Path(variant_id): Path<uuid::Uuid>,
) -> Result<Response, ApiError> {
    let mut tx = state.pool.begin().await?;
    let ctx = crate::db::rls::enrich_user_context(&mut tx, &ctx).await?;
    crate::db::rls::set_request_context(&mut tx, &ctx).await?;
    let cart_id = crate::cart::repo::get_or_create_cart(&mut tx, &ctx).await?;
    crate::cart::repo::delete_item(&mut tx, cart_id, variant_id).await?;
    tx.commit().await?;
    Ok(cart_change_response(&headers))
}

fn cart_change_response(headers: &HeaderMap) -> Response {
    if headers.contains_key("hx-request") {
        let mut response = StatusCode::NO_CONTENT.into_response();
        response.headers_mut().insert(
            header::HeaderName::from_static("hx-trigger"),
            HeaderValue::from_static("{\"cart:changed\":true}"),
        );
        response.headers_mut().insert(
            header::HeaderName::from_static("hx-redirect"),
            HeaderValue::from_static("/cart"),
        );
        response
    } else {
        Redirect::to("/cart").into_response()
    }
}

fn render_admin<T: hygienic_web::PageTemplate>(page: T) -> Result<Response, ApiError> {
    let mut response = render_private(page)?;
    response.headers_mut().insert(
        header::HeaderName::from_static("x-robots-tag"),
        HeaderValue::from_static("noindex, nofollow"),
    );
    Ok(response)
}

async fn specialist_dashboard(
    State(state): State<AppState>,
    crate::http::extract::Authenticated(ctx): crate::http::extract::Authenticated,
) -> Result<Response, ApiError> {
    let mut tx = state.pool.begin().await?;
    let ctx = crate::db::rls::enrich_user_context(&mut tx, &ctx).await?;
    let actor = crate::db::rls::resolve_specialist_actor(&mut tx, &ctx).await?;
    let dashboard = crate::specialists::repo::dashboard(&mut tx, actor.specialist_id).await?;
    tx.commit().await?;
    render_private(SpecialistDashboardPage {
        title: "Specialist workspace".into(),
        description: "Your consultation activity and service settings.".into(),
        display_name: dashboard.display_name,
        status: dashboard.status,
        upcoming: dashboard.upcoming_bookings.to_string(),
        active: dashboard.active_consultations.to_string(),
        completed: dashboard.completed_consultations.to_string(),
        rating: format!("{:.1}", dashboard.average_rating),
        payable: format!("UGX {}", dashboard.payable_balance_ugx),
    })
}

async fn specialist_bookings(
    State(state): State<AppState>,
    crate::http::extract::Authenticated(ctx): crate::http::extract::Authenticated,
) -> Result<Response, ApiError> {
    let mut tx = state.pool.begin().await?;
    let ctx = crate::db::rls::enrich_user_context(&mut tx, &ctx).await?;
    let actor = crate::db::rls::resolve_specialist_actor(&mut tx, &ctx).await?;
    let rows = sqlx::query(
        "SELECT b.id, b.booking_number, b.status::text AS status, b.mode::text AS mode,
                b.scheduled_start, b.price_ugx, b.version, cs.title AS service_title,
                split_part(p.display_name, ' ', 1) AS client_first_name
         FROM app.bookings b
         JOIN app.profiles p ON p.id = b.client_user_id
         JOIN app.consult_services cs ON cs.id = b.service_id
         WHERE b.specialist_id = $1
         ORDER BY b.scheduled_start DESC NULLS LAST, b.created_at DESC LIMIT 100",
    )
    .bind(actor.specialist_id)
    .fetch_all(&mut *tx)
    .await?;
    tx.commit().await?;
    let kampala = chrono::FixedOffset::east_opt(3 * 60 * 60).expect("valid Kampala offset");
    let bookings = rows
        .into_iter()
        .map(|row| {
            let status: String = row.get("status");
            let scheduled: Option<chrono::DateTime<chrono::Utc>> = row.get("scheduled_start");
            SpecialistBookingRow {
                id: row.get::<uuid::Uuid, _>("id").to_string(),
                booking_number: row.get("booking_number"),
                client_first_name: row.get("client_first_name"),
                service_title: row.get("service_title"),
                mode: row.get("mode"),
                status: status.clone(),
                status_class: format!(
                    "status-{}",
                    crate::web::status::booking_status_class(&status)
                ),
                scheduled: scheduled
                    .map(|value| {
                        value
                            .with_timezone(&kampala)
                            .format("%a, %d %b · %H:%M EAT")
                            .to_string()
                    })
                    .unwrap_or_else(|| "Time to be arranged".into()),
                price: format!("UGX {}", row.get::<i64, _>("price_ugx")),
                version: row.get::<i32, _>("version").to_string(),
                can_start: status == "confirmed",
                can_complete: status == "in_progress",
                can_no_show: status == "confirmed",
            }
        })
        .collect();
    render_private(SpecialistBookingsPage {
        title: "Consultation bookings".into(),
        description: "Bookings assigned to your specialist account.".into(),
        bookings,
    })
}

#[derive(Debug, Deserialize)]
struct SpecialistBookingVersionForm {
    expected_version: i32,
    reason: Option<String>,
}

async fn specialist_start_booking(
    State(state): State<AppState>,
    crate::http::extract::Authenticated(ctx): crate::http::extract::Authenticated,
    Path(booking_id): Path<uuid::Uuid>,
    Form(form): Form<SpecialistBookingVersionForm>,
) -> Result<Response, ApiError> {
    let mut tx = state.pool.begin().await?;
    let ctx = crate::db::rls::enrich_user_context(&mut tx, &ctx).await?;
    let actor = crate::db::rls::resolve_specialist_actor(&mut tx, &ctx).await?;
    crate::consultations::service::change_status(
        &mut tx,
        &state.cipher,
        &actor.ctx,
        booking_id,
        crate::consultations::dto::BookingStatusRequest {
            status: "in_progress".into(),
            expected_version: form.expected_version,
            reason: None,
        },
    )
    .await?;
    tx.commit().await?;
    Ok(Redirect::to("/practice/bookings").into_response())
}

async fn specialist_no_show(
    State(state): State<AppState>,
    crate::http::extract::Authenticated(ctx): crate::http::extract::Authenticated,
    Path(booking_id): Path<uuid::Uuid>,
    Form(form): Form<SpecialistBookingVersionForm>,
) -> Result<Response, ApiError> {
    let mut tx = state.pool.begin().await?;
    let ctx = crate::db::rls::enrich_user_context(&mut tx, &ctx).await?;
    let actor = crate::db::rls::resolve_specialist_actor(&mut tx, &ctx).await?;
    crate::consultations::service::change_status(
        &mut tx,
        &state.cipher,
        &actor.ctx,
        booking_id,
        crate::consultations::dto::BookingStatusRequest {
            status: "no_show".into(),
            expected_version: form.expected_version,
            reason: form.reason,
        },
    )
    .await?;
    tx.commit().await?;
    Ok(Redirect::to("/practice/bookings").into_response())
}

#[derive(Debug, Deserialize)]
struct SpecialistCompleteForm {
    expected_version: i32,
    summary: String,
    self_care_plan: Option<String>,
    referral_note: Option<String>,
    escalated: Option<String>,
    #[serde(default)]
    product_suggestions: Vec<uuid::Uuid>,
}

async fn specialist_complete_booking(
    State(state): State<AppState>,
    crate::http::extract::Authenticated(ctx): crate::http::extract::Authenticated,
    Path(booking_id): Path<uuid::Uuid>,
    Form(form): Form<SpecialistCompleteForm>,
) -> Result<Response, ApiError> {
    let outcome = crate::specialists::dto::CompleteConsultRequest {
        summary: form.summary,
        self_care_plan: form.self_care_plan,
        referral_note: form.referral_note,
        escalated: form.escalated.is_some(),
        product_suggestions: form.product_suggestions,
    };
    outcome.validate()?;
    let mut tx = state.pool.begin().await?;
    let ctx = crate::db::rls::enrich_user_context(&mut tx, &ctx).await?;
    let actor = crate::db::rls::resolve_specialist_actor(&mut tx, &ctx).await?;
    crate::specialists::repo::complete_consultation(
        &mut tx,
        &state.cipher,
        &actor.ctx,
        actor.specialist_id,
        booking_id,
        form.expected_version,
        outcome,
    )
    .await?;
    tx.commit().await?;
    Ok(Redirect::to("/practice/bookings").into_response())
}

async fn specialist_services(
    State(state): State<AppState>,
    crate::http::extract::Authenticated(ctx): crate::http::extract::Authenticated,
) -> Result<Response, ApiError> {
    let mut tx = state.pool.begin().await?;
    let ctx = crate::db::rls::enrich_user_context(&mut tx, &ctx).await?;
    let actor = crate::db::rls::resolve_specialist_actor(&mut tx, &ctx).await?;
    let rows = sqlx::query(
        "SELECT id, title, mode::text AS mode, duration_min, price_ugx, is_free
         FROM app.consult_services WHERE specialist_id = $1 ORDER BY created_at",
    )
    .bind(actor.specialist_id)
    .fetch_all(&mut *tx)
    .await?;
    tx.commit().await?;
    let services = rows
        .into_iter()
        .map(|row| {
            let free: bool = row.get("is_free");
            let price: i64 = row.get("price_ugx");
            SpecialistServiceView {
                id: row.get::<uuid::Uuid, _>("id").to_string(),
                title: row.get("title"),
                mode: row.get("mode"),
                duration: format!("{} minutes", row.get::<i32, _>("duration_min")),
                price: if free {
                    "Free".into()
                } else {
                    format!("UGX {}", price)
                },
            }
        })
        .collect();
    render_private(SpecialistServicesPage {
        title: "Your services".into(),
        description: "Manage the consultation services shoppers can book.".into(),
        services,
    })
}

#[derive(Debug, Deserialize)]
struct SpecialistServiceForm {
    title: String,
    mode: String,
    duration_min: i32,
    price_ugx: i64,
    is_free: Option<String>,
    description: Option<String>,
    is_active: Option<String>,
}

async fn specialist_create_service(
    State(state): State<AppState>,
    crate::http::extract::Authenticated(ctx): crate::http::extract::Authenticated,
    Form(form): Form<SpecialistServiceForm>,
) -> Result<Response, ApiError> {
    let payload = crate::specialists::dto::UpsertServiceRequest {
        title: form.title,
        mode: form.mode,
        duration_min: form.duration_min,
        price_ugx: form.price_ugx,
        is_free: form.is_free.is_some(),
        description: form.description,
        is_active: form.is_active.is_some(),
    };
    payload.validate()?;
    let mut tx = state.pool.begin().await?;
    let ctx = crate::db::rls::enrich_user_context(&mut tx, &ctx).await?;
    let actor = crate::db::rls::resolve_specialist_actor(&mut tx, &ctx).await?;
    crate::specialists::repo::upsert_service(&mut tx, actor.specialist_id, None, payload).await?;
    tx.commit().await?;
    Ok(Redirect::to("/practice/services").into_response())
}

async fn specialist_availability(
    State(state): State<AppState>,
    crate::http::extract::Authenticated(ctx): crate::http::extract::Authenticated,
) -> Result<Response, ApiError> {
    let mut tx = state.pool.begin().await?;
    let ctx = crate::db::rls::enrich_user_context(&mut tx, &ctx).await?;
    let actor = crate::db::rls::resolve_specialist_actor(&mut tx, &ctx).await?;
    let rows = sqlx::query(
        "SELECT weekday, start_minute, end_minute FROM app.availability_rules
         WHERE specialist_id = $1 ORDER BY weekday, start_minute",
    )
    .bind(actor.specialist_id)
    .fetch_all(&mut *tx)
    .await?;
    tx.commit().await?;
    let weekdays = [
        "Monday",
        "Tuesday",
        "Wednesday",
        "Thursday",
        "Friday",
        "Saturday",
        "Sunday",
    ];
    let rules = rows
        .into_iter()
        .map(|row| {
            let day: i16 = row.get("weekday");
            let start: i16 = row.get("start_minute");
            let end: i16 = row.get("end_minute");
            AvailabilityRuleView {
                weekday: weekdays.get(day as usize).unwrap_or(&"Day").to_string(),
                hours: format!(
                    "{:02}:{:02}–{:02}:{:02}",
                    start / 60,
                    start % 60,
                    end / 60,
                    end % 60
                ),
            }
        })
        .collect();
    render_private(SpecialistAvailabilityPage {
        title: "Availability".into(),
        description: "Set the weekly times when clients can book you.".into(),
        rules,
    })
}

#[derive(Debug, Deserialize)]
struct SpecialistAvailabilityForm {
    weekday: i16,
    start_time: String,
    end_time: String,
}

fn parse_hhmm(value: &str) -> Result<i16, ApiError> {
    let (hours, minutes) = value
        .split_once(':')
        .ok_or_else(|| ApiError::Validation("Enter a valid time.".into()))?;
    let hours: i16 = hours
        .parse()
        .map_err(|_| ApiError::Validation("Enter a valid time.".into()))?;
    let minutes: i16 = minutes
        .parse()
        .map_err(|_| ApiError::Validation("Enter a valid time.".into()))?;
    if !(0..=23).contains(&hours) || !(0..=59).contains(&minutes) {
        return Err(ApiError::Validation("Enter a valid time.".into()));
    }
    Ok(hours * 60 + minutes)
}

async fn specialist_add_availability(
    State(state): State<AppState>,
    crate::http::extract::Authenticated(ctx): crate::http::extract::Authenticated,
    Form(form): Form<SpecialistAvailabilityForm>,
) -> Result<Response, ApiError> {
    let start_minute = parse_hhmm(&form.start_time)?;
    let end_minute = parse_hhmm(&form.end_time)?;
    let mut rules = vec![crate::specialists::dto::AvailabilityRuleRequest {
        weekday: form.weekday,
        start_minute,
        end_minute,
    }];
    for rule in &rules {
        rule.validate()?;
    }
    let mut tx = state.pool.begin().await?;
    let ctx = crate::db::rls::enrich_user_context(&mut tx, &ctx).await?;
    let actor = crate::db::rls::resolve_specialist_actor(&mut tx, &ctx).await?;
    let existing = sqlx::query(
        "SELECT weekday, start_minute, end_minute FROM app.availability_rules
         WHERE specialist_id = $1 ORDER BY weekday, start_minute",
    )
    .bind(actor.specialist_id)
    .fetch_all(&mut *tx)
    .await?;
    let mut all_rules: Vec<crate::specialists::dto::AvailabilityRuleRequest> = existing
        .into_iter()
        .map(|row| crate::specialists::dto::AvailabilityRuleRequest {
            weekday: row.get("weekday"),
            start_minute: row.get("start_minute"),
            end_minute: row.get("end_minute"),
        })
        .collect();
    all_rules.append(&mut rules);
    crate::specialists::repo::replace_availability(&mut tx, actor.specialist_id, all_rules).await?;
    tx.commit().await?;
    Ok(Redirect::to("/practice/availability").into_response())
}

async fn admin_dashboard(
    State(state): State<AppState>,
    crate::http::extract::Authenticated(ctx): crate::http::extract::Authenticated,
) -> Result<Response, ApiError> {
    let mut tx = state.pool.begin().await?;
    let ctx = crate::db::rls::enrich_user_context(&mut tx, &ctx).await?;
    crate::db::rls::resolve_admin_actor(&mut tx, &ctx).await?;
    let row = sqlx::query(
        "SELECT
          (SELECT COUNT(*) FROM app.vendors WHERE status = 'pending_review')::bigint AS vendors,
          (SELECT COUNT(*) FROM app.specialists WHERE status = 'pending_review')::bigint AS specialists,
          (SELECT COUNT(*) FROM app.products WHERE status = 'pending_review')::bigint AS products,
          (SELECT COUNT(*) FROM app.payout_destination_changes WHERE status = 'pending')::bigint AS payouts"
    ).fetch_one(&mut *tx).await?;
    tx.commit().await?;
    render_admin(AdminDashboardPage {
        title: "Administration".into(),
        description: "Moderation and sensitive-access queues.".into(),
        vendors_pending: row.get::<i64, _>("vendors").to_string(),
        specialists_pending: row.get::<i64, _>("specialists").to_string(),
        products_pending: row.get::<i64, _>("products").to_string(),
        payout_changes_pending: row.get::<i64, _>("payouts").to_string(),
    })
}

async fn admin_queue(
    state: AppState,
    ctx: crate::auth::context::RequestContext,
    entity_type: &str,
) -> Result<Response, ApiError> {
    let mut tx = state.pool.begin().await?;
    let ctx = crate::db::rls::enrich_user_context(&mut tx, &ctx).await?;
    crate::db::rls::resolve_admin_actor(&mut tx, &ctx).await?;
    let sql = match entity_type {
        "vendor" => "SELECT id::text AS id, name, status::text AS status, created_at, ARRAY[]::text[] AS category_ids, false AS requires_categories FROM app.vendors WHERE status = 'pending_review' ORDER BY created_at LIMIT 100",
        "specialist" => "SELECT s.id::text AS id, s.display_name AS name, s.status::text AS status, s.created_at, COALESCE((SELECT array_agg(sc.category_id::text ORDER BY sc.category_id) FROM app.specialist_categories sc WHERE sc.specialist_id = s.id AND sc.approved_by IS NOT NULL), ARRAY[]::text[]) AS category_ids, (s.scope_flag = 'clinical') AS requires_categories FROM app.specialists s WHERE s.status = 'pending_review' ORDER BY s.created_at LIMIT 100",
        "product" => "SELECT id::text AS id, name, status::text AS status, created_at, ARRAY[]::text[] AS category_ids, false AS requires_categories FROM app.products WHERE status = 'pending_review' ORDER BY created_at LIMIT 100",
        _ => return Err(ApiError::Validation("unknown moderation queue".into())),
    };
    let rows = sqlx::query(sql).fetch_all(&mut *tx).await?;
    let category_rows = if entity_type == "specialist" {
        sqlx::query(
            "SELECT id::text AS id, name FROM app.categories WHERE is_active AND allows_consultation ORDER BY name",
        )
        .fetch_all(&mut *tx)
        .await?
    } else {
        Vec::new()
    };
    let available_categories: Vec<(String, String)> = category_rows
        .into_iter()
        .map(|row| (row.get("id"), row.get("name")))
        .collect();
    tx.commit().await?;
    let kampala = chrono::FixedOffset::east_opt(3 * 60 * 60).expect("valid Kampala offset");
    let items = rows
        .into_iter()
        .map(|row| {
            let submitted: chrono::DateTime<chrono::Utc> = row.get("created_at");
            let selected_categories: Vec<String> = row.get("category_ids");
            let categories = available_categories
                .iter()
                .map(|(id, name)| AdminCategoryOption {
                    id: id.clone(),
                    name: name.clone(),
                    selected: selected_categories.iter().any(|selected| selected == id),
                })
                .collect();
            AdminQueueItem {
                id: row.get("id"),
                name: row.get("name"),
                status: row.get("status"),
                submitted_at: submitted
                    .with_timezone(&kampala)
                    .format("%d %b %Y · %H:%M")
                    .to_string(),
                categories,
                requires_categories: row.get("requires_categories"),
            }
        })
        .collect();
    let title = match entity_type {
        "vendor" => "Vendor review",
        "specialist" => "Specialist review",
        _ => "Product review",
    };
    render_admin(AdminQueuePage {
        title: title.into(),
        description: "Review each submission and leave a decision note.".into(),
        queue_title: title.into(),
        entity_type: entity_type.into(),
        items,
    })
}

async fn admin_queue_vendors(
    State(state): State<AppState>,
    crate::http::extract::Authenticated(ctx): crate::http::extract::Authenticated,
) -> Result<Response, ApiError> {
    admin_queue(state, ctx, "vendor").await
}

async fn admin_queue_specialists(
    State(state): State<AppState>,
    crate::http::extract::Authenticated(ctx): crate::http::extract::Authenticated,
) -> Result<Response, ApiError> {
    admin_queue(state, ctx, "specialist").await
}

async fn admin_queue_products(
    State(state): State<AppState>,
    crate::http::extract::Authenticated(ctx): crate::http::extract::Authenticated,
) -> Result<Response, ApiError> {
    admin_queue(state, ctx, "product").await
}

#[derive(Debug, Deserialize)]
struct AdminDecisionForm {
    decision: String,
    note: String,
}

async fn admin_vendor_decision(
    State(state): State<AppState>,
    crate::http::extract::Authenticated(ctx): crate::http::extract::Authenticated,
    Path(entity_id): Path<uuid::Uuid>,
    Form(form): Form<AdminDecisionForm>,
) -> Result<Response, ApiError> {
    let payload = crate::admin::dto::ModerationRequest {
        decision: form.decision,
        note: form.note,
    };
    payload.validate()?;
    let mut tx = state.pool.begin().await?;
    let ctx = crate::db::rls::enrich_user_context(&mut tx, &ctx).await?;
    let actor = crate::db::rls::resolve_admin_actor(&mut tx, &ctx).await?;
    crate::admin::repo::moderate_vendor(&mut tx, &actor, entity_id, payload).await?;
    tx.commit().await?;
    Ok(Redirect::to("/admin/vendors").into_response())
}

async fn admin_specialist_decision(
    State(state): State<AppState>,
    crate::http::extract::Authenticated(ctx): crate::http::extract::Authenticated,
    Path(entity_id): Path<uuid::Uuid>,
    Form(form): Form<AdminDecisionForm>,
) -> Result<Response, ApiError> {
    let payload = crate::admin::dto::ModerationRequest {
        decision: form.decision,
        note: form.note,
    };
    payload.validate()?;
    let mut tx = state.pool.begin().await?;
    let ctx = crate::db::rls::enrich_user_context(&mut tx, &ctx).await?;
    let actor = crate::db::rls::resolve_admin_actor(&mut tx, &ctx).await?;
    crate::admin::repo::moderate_specialist(&mut tx, &actor, entity_id, payload).await?;
    tx.commit().await?;
    Ok(Redirect::to("/admin/specialists").into_response())
}

#[derive(Debug, Deserialize)]
struct AdminSpecialistCategoriesForm {
    #[serde(default)]
    category_ids: Vec<uuid::Uuid>,
    note: String,
}

async fn admin_specialist_categories(
    State(state): State<AppState>,
    crate::http::extract::Authenticated(ctx): crate::http::extract::Authenticated,
    Path(entity_id): Path<uuid::Uuid>,
    Form(form): Form<AdminSpecialistCategoriesForm>,
) -> Result<Response, ApiError> {
    let payload = crate::admin::dto::SpecialistCategoryAssignmentRequest {
        category_ids: form.category_ids,
        note: form.note,
    };
    payload.validate()?;
    let mut tx = state.pool.begin().await?;
    let ctx = crate::db::rls::enrich_user_context(&mut tx, &ctx).await?;
    let actor = crate::db::rls::resolve_admin_actor(&mut tx, &ctx).await?;
    crate::admin::repo::set_specialist_categories(&mut tx, &actor, entity_id, payload).await?;
    tx.commit().await?;
    Ok(Redirect::to("/admin/specialists").into_response())
}

async fn admin_product_decision(
    State(state): State<AppState>,
    crate::http::extract::Authenticated(ctx): crate::http::extract::Authenticated,
    Path(entity_id): Path<uuid::Uuid>,
    Form(form): Form<AdminDecisionForm>,
) -> Result<Response, ApiError> {
    let payload = crate::admin::dto::ModerationRequest {
        decision: form.decision,
        note: form.note,
    };
    payload.validate()?;
    let mut tx = state.pool.begin().await?;
    let ctx = crate::db::rls::enrich_user_context(&mut tx, &ctx).await?;
    crate::db::rls::resolve_admin_actor(&mut tx, &ctx).await?;
    crate::admin::repo::moderate_product(&mut tx, entity_id, payload).await?;
    tx.commit().await?;
    Ok(Redirect::to("/admin/products").into_response())
}

async fn admin_queue_payout_changes(
    State(state): State<AppState>,
    crate::http::extract::Authenticated(ctx): crate::http::extract::Authenticated,
) -> Result<Response, ApiError> {
    let mut tx = state.pool.begin().await?;
    let ctx = crate::db::rls::enrich_user_context(&mut tx, &ctx).await?;
    crate::db::rls::resolve_admin_actor(&mut tx, &ctx).await?;
    let rows = sqlx::query(
        "SELECT p.id::text AS id, COALESCE(v.name, s.display_name, 'Account') AS name,
                p.status::text AS status, p.created_at
         FROM app.payout_destination_changes p
         LEFT JOIN app.vendors v ON v.id = p.vendor_id
         LEFT JOIN app.specialists s ON s.id = p.specialist_id
         WHERE p.status = 'pending' ORDER BY p.created_at LIMIT 100",
    )
    .fetch_all(&mut *tx)
    .await?;
    tx.commit().await?;
    let kampala = chrono::FixedOffset::east_opt(3 * 60 * 60).expect("valid Kampala offset");
    let items = rows
        .into_iter()
        .map(|row| {
            let submitted: chrono::DateTime<chrono::Utc> = row.get("created_at");
            AdminQueueItem {
                id: row.get("id"),
                name: row.get("name"),
                status: row.get("status"),
                submitted_at: submitted
                    .with_timezone(&kampala)
                    .format("%d %b %Y · %H:%M")
                    .to_string(),
                categories: Vec::new(),
                requires_categories: false,
            }
        })
        .collect();
    render_admin(AdminQueuePage {
        title: "Payout destination changes".into(),
        description: "Review payout destination changes before they take effect.".into(),
        queue_title: "Payout destination changes".into(),
        entity_type: "payout".into(),
        items,
    })
}

#[derive(Debug, Deserialize)]
struct AdminPayoutForm {
    decision: String,
    note: String,
}

async fn admin_payout_decision(
    State(state): State<AppState>,
    crate::http::extract::Authenticated(ctx): crate::http::extract::Authenticated,
    Path(change_id): Path<i64>,
    Form(form): Form<AdminPayoutForm>,
) -> Result<Response, ApiError> {
    let payload = crate::admin::dto::PayoutDecisionRequest {
        decision: form.decision,
        note: form.note,
    };
    payload.validate()?;
    let mut tx = state.pool.begin().await?;
    let ctx = crate::db::rls::enrich_user_context(&mut tx, &ctx).await?;
    let actor = crate::db::rls::resolve_admin_actor(&mut tx, &ctx).await?;
    crate::admin::repo::decide_payout_destination(&mut tx, &actor, change_id, payload).await?;
    tx.commit().await?;
    Ok(Redirect::to("/admin/payout-destination-changes").into_response())
}

async fn admin_sensitive_page(
    Path(booking_id): Path<uuid::Uuid>,
    crate::http::extract::Authenticated(ctx): crate::http::extract::Authenticated,
    State(state): State<AppState>,
) -> Result<Response, ApiError> {
    let mut tx = state.pool.begin().await?;
    let ctx = crate::db::rls::enrich_user_context(&mut tx, &ctx).await?;
    crate::db::rls::resolve_admin_actor(&mut tx, &ctx).await?;
    tx.commit().await?;
    render_admin(AdminSensitivePage {
        title: "Sensitive consultation access".into(),
        description: "Access is audited and requires a reason.".into(),
        booking_id: booking_id.to_string(),
        messages: Vec::new(),
        has_messages: false,
    })
}

#[derive(Debug, Deserialize)]
struct AdminSensitiveForm {
    reason: String,
}

async fn admin_read_sensitive(
    State(state): State<AppState>,
    crate::http::extract::Authenticated(ctx): crate::http::extract::Authenticated,
    Path(booking_id): Path<uuid::Uuid>,
    Form(form): Form<AdminSensitiveForm>,
) -> Result<Response, ApiError> {
    let payload = crate::admin::dto::SensitiveAccessRequest {
        reason: form.reason,
    };
    payload.validate()?;
    let mut tx = state.pool.begin().await?;
    let ctx = crate::db::rls::enrich_user_context(&mut tx, &ctx).await?;
    crate::db::rls::resolve_admin_actor(&mut tx, &ctx).await?;
    let messages = crate::admin::repo::read_sensitive_messages(
        &mut tx,
        &state.cipher,
        booking_id,
        payload.reason,
    )
    .await?;
    tx.commit().await?;
    let kampala = chrono::FixedOffset::east_opt(3 * 60 * 60).expect("valid Kampala offset");
    let messages: Vec<ConsultMessageView> = messages
        .into_iter()
        .map(|message| ConsultMessageView {
            sender_label: message.sender_role,
            sent_at: message
                .created_at
                .with_timezone(&kampala)
                .format("%d %b · %H:%M")
                .to_string(),
            body: message.body,
        })
        .collect();
    render_admin(AdminSensitivePage {
        title: "Sensitive consultation content".into(),
        description: "This access has been recorded for audit.".into(),
        booking_id: booking_id.to_string(),
        has_messages: !messages.is_empty(),
        messages,
    })
}

async fn agents_page(
    State(state): State<AppState>,
    crate::http::extract::Authenticated(ctx): crate::http::extract::Authenticated,
) -> Result<Response, ApiError> {
    let mut tx = state.pool.begin().await?;
    let ctx = crate::db::rls::enrich_user_context(&mut tx, &ctx).await?;
    crate::db::rls::set_request_context(&mut tx, &ctx).await?;
    let agents = crate::agentapi::service::list_agents(&mut tx).await?;
    tx.commit().await?;
    let kampala = chrono::FixedOffset::east_opt(3 * 60 * 60).expect("valid Kampala offset");
    let agents = agents
        .into_iter()
        .map(|agent| AgentSummaryView {
            id: agent.id.to_string(),
            name: agent.name,
            client_id: agent.client_id,
            scopes: agent.scopes.join(", "),
            per_order_limit: format!("UGX {}", agent.per_order_limit_ugx),
            daily_limit: format!("UGX {}", agent.daily_limit_ugx),
            requires_confirmation: agent.requires_confirmation,
            status: agent.status,
            expires_at: agent
                .expires_at
                .with_timezone(&kampala)
                .format("%d %b %Y")
                .to_string(),
            last_used: agent
                .last_used_at
                .map(|value| {
                    value
                        .with_timezone(&kampala)
                        .format("%d %b %Y · %H:%M")
                        .to_string()
                })
                .unwrap_or_else(|| "Not used yet".into()),
        })
        .collect();
    render_private(AgentsPage {
        title: "Shopping agents".into(),
        description: "Manage the agents allowed to act within your account limits.".into(),
        agents,
    })
}

#[derive(Debug, Deserialize)]
struct CreateAgentForm {
    name: String,
    scopes: Vec<String>,
    per_order_limit_ugx: i64,
    daily_limit_ugx: i64,
    requires_confirmation: Option<String>,
    allowed_payment_methods: Vec<String>,
    expires_in_days: i64,
}

async fn create_agent_from_form(
    State(state): State<AppState>,
    crate::http::extract::Authenticated(ctx): crate::http::extract::Authenticated,
    Form(form): Form<CreateAgentForm>,
) -> Result<Response, ApiError> {
    let display_name = form.name.clone();
    let payload = crate::agentapi::dto::CreateAgentRequest {
        name: form.name,
        scopes: form.scopes,
        per_order_limit_ugx: form.per_order_limit_ugx,
        daily_limit_ugx: form.daily_limit_ugx,
        requires_confirmation: form.requires_confirmation.is_some(),
        allowed_payment_methods: form.allowed_payment_methods,
        expires_in_days: form.expires_in_days,
    };
    payload.validate()?;
    let mut tx = state.pool.begin().await?;
    let ctx = crate::db::rls::enrich_user_context(&mut tx, &ctx).await?;
    crate::db::rls::set_request_context(&mut tx, &ctx).await?;
    let created = crate::agentapi::service::create_agent(&mut tx, &ctx, payload).await?;
    tx.commit().await?;
    let kampala = chrono::FixedOffset::east_opt(3 * 60 * 60).expect("valid Kampala offset");
    render_private(AgentCreatedPage {
        title: "Agent created".into(),
        description: "Copy this secret now. It cannot be retrieved again.".into(),
        name: display_name,
        client_id: created.client_id,
        token: created.token,
        scopes: created.scopes.join(", "),
        expires_at: created
            .expires_at
            .with_timezone(&kampala)
            .format("%d %b %Y")
            .to_string(),
    })
}

async fn revoke_agent_from_form(
    State(state): State<AppState>,
    crate::http::extract::Authenticated(ctx): crate::http::extract::Authenticated,
    Path(agent_id): Path<uuid::Uuid>,
) -> Result<Response, ApiError> {
    let mut tx = state.pool.begin().await?;
    let ctx = crate::db::rls::enrich_user_context(&mut tx, &ctx).await?;
    crate::db::rls::set_request_context(&mut tx, &ctx).await?;
    crate::agentapi::service::revoke_agent(&mut tx, agent_id).await?;
    tx.commit().await?;
    Ok(Redirect::to("/account/agents").into_response())
}

async fn vendor_register_page(
    State(state): State<AppState>,
    crate::http::extract::Authenticated(ctx): crate::http::extract::Authenticated,
) -> Result<Response, ApiError> {
    let mut tx = state.pool.begin().await?;
    let ctx = crate::db::rls::enrich_user_context(&mut tx, &ctx).await?;
    crate::db::rls::set_request_context(&mut tx, &ctx).await?;
    let mut divisions = sqlx::query_scalar::<_, String>("SELECT DISTINCT division::text FROM app.delivery_zones WHERE is_active ORDER BY division::text")
        .fetch_all(&mut *tx).await?;
    tx.commit().await?;
    // Keep vendor onboarding available before delivery zones are activated.
    // These are the exact values allowed by the vendors.division database constraint.
    if divisions.is_empty() {
        divisions = vec![
            "central".to_owned(),
            "kawempe".to_owned(),
            "makindye".to_owned(),
            "nakawa".to_owned(),
            "rubaga".to_owned(),
            "wakiso".to_owned(),
        ];
    }
    render_private(VendorRegistrationPage {
        title: "Register your shop".into(),
        description: "Create a shop profile for review.".into(),
        divisions,
    })
}

#[derive(Debug, Deserialize)]
struct VendorRegistrationForm {
    name: String,
    slug: String,
    tagline: Option<String>,
    description: Option<String>,
    division: String,
    pickup_address: String,
    contact_phone: String,
}

async fn vendor_register(
    State(state): State<AppState>,
    crate::http::extract::Authenticated(ctx): crate::http::extract::Authenticated,
    Form(form): Form<VendorRegistrationForm>,
) -> Result<Response, ApiError> {
    let payload = crate::vendor::dto::CreateVendorRequest {
        name: form.name,
        slug: form.slug,
        tagline: form.tagline,
        description: form.description,
        division: form.division,
        pickup_address: form.pickup_address,
        contact_phone: form.contact_phone,
    };
    payload.validate()?;
    let mut tx = state.pool.begin().await?;
    let ctx = crate::db::rls::enrich_user_context(&mut tx, &ctx).await?;
    crate::db::rls::set_request_context(&mut tx, &ctx).await?;
    crate::vendor::repo::create_vendor(&mut tx, &ctx, payload).await?;
    tx.commit().await?;
    Ok(Redirect::to("/shop/dashboard").into_response())
}

async fn vendor_dashboard(
    State(state): State<AppState>,
    crate::http::extract::Authenticated(ctx): crate::http::extract::Authenticated,
) -> Result<Response, ApiError> {
    let mut tx = state.pool.begin().await?;
    let ctx = crate::db::rls::enrich_user_context(&mut tx, &ctx).await?;
    let actor = crate::db::rls::resolve_vendor_actor(&mut tx, &ctx, None).await?;
    let dashboard = crate::vendor::repo::dashboard(&mut tx, actor.vendor_id).await?;
    tx.commit().await?;
    render_private(VendorDashboardPage {
        title: "Shop dashboard".into(),
        description: "Your shop activity and fulfilment overview.".into(),
        vendor_id: dashboard.vendor_id.to_string(),
        vendor_name: dashboard.name,
        vendor_status: dashboard.status,
        active_products: dashboard.active_products.to_string(),
        orders_to_fulfil: dashboard.orders_to_fulfil.to_string(),
        orders_in_transit: dashboard.orders_in_transit.to_string(),
        low_stock_variants: dashboard.low_stock_variants.to_string(),
        payable_balance: format!("UGX {}", dashboard.payable_balance_ugx),
    })
}

async fn vendor_products(
    State(state): State<AppState>,
    crate::http::extract::Authenticated(ctx): crate::http::extract::Authenticated,
) -> Result<Response, ApiError> {
    let mut tx = state.pool.begin().await?;
    let ctx = crate::db::rls::enrich_user_context(&mut tx, &ctx).await?;
    let actor = crate::db::rls::resolve_vendor_actor(&mut tx, &ctx, None).await?;
    let rows = sqlx::query(
        "SELECT p.id, p.name, p.status::text AS status, COUNT(pv.id) FILTER (WHERE pv.is_active)::bigint AS variants,
                COALESCE(SUM(GREATEST(pv.stock_qty - pv.reserved_qty, 0)),0)::bigint AS stock,
                p.updated_at
         FROM app.products p LEFT JOIN app.product_variants pv ON pv.product_id = p.id
         WHERE p.vendor_id = $1 AND p.deleted_at IS NULL
         GROUP BY p.id ORDER BY p.updated_at DESC LIMIT 100"
    ).bind(actor.vendor_id).fetch_all(&mut *tx).await?;
    tx.commit().await?;
    let kampala = chrono::FixedOffset::east_opt(3 * 60 * 60).expect("valid Kampala offset");
    let products = rows
        .into_iter()
        .map(|row| {
            let id: uuid::Uuid = row.get("id");
            let updated: chrono::DateTime<chrono::Utc> = row.get("updated_at");
            VendorProductRow {
                id: id.to_string(),
                name: row.get("name"),
                status: row.get("status"),
                variants: row.get::<i64, _>("variants").to_string(),
                stock: row.get::<i64, _>("stock").to_string(),
                updated_at: updated
                    .with_timezone(&kampala)
                    .format("%d %b %Y")
                    .to_string(),
                href: format!("/shop/products/{id}/variants"),
                can_submit: row.get::<i64, _>("variants") > 0,
            }
        })
        .collect();
    render_private(VendorProductsPage {
        title: "Your products".into(),
        description: "Manage products and request publication review.".into(),
        vendor_id: actor.vendor_id.to_string(),
        products,
    })
}

async fn vendor_orders(
    State(state): State<AppState>,
    crate::http::extract::Authenticated(ctx): crate::http::extract::Authenticated,
) -> Result<Response, ApiError> {
    let mut tx = state.pool.begin().await?;
    let ctx = crate::db::rls::enrich_user_context(&mut tx, &ctx).await?;
    let actor = crate::db::rls::resolve_vendor_actor(&mut tx, &ctx, None).await?;
    let rows = crate::vendor::orders::list_orders(&mut tx, actor.vendor_id, None, 50, 0).await?;
    tx.commit().await?;
    let kampala = chrono::FixedOffset::east_opt(3 * 60 * 60).expect("valid Kampala offset");
    let orders = rows
        .into_iter()
        .map(|order| VendorOrderRow {
            id: order.id.to_string(),
            order_number: order.order_number,
            status: order.status.clone(),
            status_class: format!(
                "status-{}",
                crate::web::status::order_status_class(&order.status)
            ),
            payment_method: order.payment_method,
            total: format!("UGX {}", order.total_ugx),
            placed_at: order
                .placed_at
                .with_timezone(&kampala)
                .format("%d %b %Y · %H:%M")
                .to_string(),
            version: order.version.to_string(),
            discreet: order.discreet_packaging,
            can_pack: matches!(order.status.as_str(), "paid" | "cod_confirmed"),
            can_dispatch: order.status == "packing",
            can_cancel: matches!(order.status.as_str(), "paid" | "cod_confirmed" | "packing"),
        })
        .collect();
    render_private(VendorOrdersPage {
        title: "Shop orders".into(),
        description: "Orders belonging to your shop.".into(),
        orders,
    })
}

async fn update_vendor_order_status(
    State(state): State<AppState>,
    crate::http::extract::Authenticated(ctx): crate::http::extract::Authenticated,
    Path(order_id): Path<uuid::Uuid>,
    Form(form): Form<VendorOrderStatusForm>,
) -> Result<Response, ApiError> {
    let mut tx = state.pool.begin().await?;
    let ctx = crate::db::rls::enrich_user_context(&mut tx, &ctx).await?;
    let actor = crate::db::rls::resolve_vendor_actor(&mut tx, &ctx, None).await?;
    crate::vendor::orders::set_status(
        &mut tx,
        &actor.ctx,
        actor.vendor_id,
        order_id,
        crate::vendor::dto::VendorOrderStatusRequest {
            status: form.status,
            expected_version: form.expected_version,
            reason: form.reason,
        },
    )
    .await?;
    tx.commit().await?;
    Ok(Redirect::to("/shop/orders").into_response())
}

#[derive(Debug, Deserialize)]
struct VendorOrderStatusForm {
    status: String,
    expected_version: i32,
    reason: Option<String>,
}

async fn vendor_inventory(
    State(state): State<AppState>,
    crate::http::extract::Authenticated(ctx): crate::http::extract::Authenticated,
) -> Result<Response, ApiError> {
    let mut tx = state.pool.begin().await?;
    let ctx = crate::db::rls::enrich_user_context(&mut tx, &ctx).await?;
    let actor = crate::db::rls::resolve_vendor_actor(&mut tx, &ctx, None).await?;
    let rows = sqlx::query(
        "SELECT pv.id, pv.sku, pv.label, pv.stock_qty, pv.reserved_qty,
                GREATEST(pv.stock_qty - pv.reserved_qty,0)::int AS available_qty,
                pv.low_stock_threshold, p.name AS product_name
         FROM app.product_variants pv JOIN app.products p ON p.id = pv.product_id
         WHERE pv.vendor_id = $1 AND pv.is_active
         ORDER BY p.name, pv.label LIMIT 200",
    )
    .bind(actor.vendor_id)
    .fetch_all(&mut *tx)
    .await?;
    tx.commit().await?;
    let rows = rows
        .into_iter()
        .map(|row| VendorInventoryRow {
            variant_id: row.get::<uuid::Uuid, _>("id").to_string(),
            product_name: row.get("product_name"),
            label: row.get("label"),
            sku: row.get("sku"),
            stock: row.get::<i32, _>("stock_qty").to_string(),
            reserved: row.get::<i32, _>("reserved_qty").to_string(),
            available: row.get::<i32, _>("available_qty").to_string(),
            low_threshold: row.get::<i32, _>("low_stock_threshold").to_string(),
        })
        .collect();
    render_private(VendorInventoryPage {
        title: "Inventory".into(),
        description: "Available stock is calculated by the server.".into(),
        rows,
    })
}

#[derive(Debug, Deserialize)]
struct VendorStockForm {
    delta: i32,
    reason: String,
    note: Option<String>,
}

async fn adjust_vendor_stock(
    State(state): State<AppState>,
    crate::http::extract::Authenticated(ctx): crate::http::extract::Authenticated,
    Path(variant_id): Path<uuid::Uuid>,
    Form(form): Form<VendorStockForm>,
) -> Result<Response, ApiError> {
    let payload = crate::vendor::dto::AdjustStockRequest {
        delta: form.delta,
        reason: form.reason,
        note: form.note,
    };
    payload.validate()?;
    let mut tx = state.pool.begin().await?;
    let ctx = crate::db::rls::enrich_user_context(&mut tx, &ctx).await?;
    let actor = crate::db::rls::resolve_vendor_actor(&mut tx, &ctx, None).await?;
    crate::vendor::repo::adjust_stock(&mut tx, &actor.ctx, actor.vendor_id, variant_id, payload)
        .await?;
    tx.commit().await?;
    Ok(Redirect::to("/shop/inventory").into_response())
}

async fn new_vendor_product_page(
    State(state): State<AppState>,
    crate::http::extract::Authenticated(ctx): crate::http::extract::Authenticated,
) -> Result<Response, ApiError> {
    let mut tx = state.pool.begin().await?;
    let ctx = crate::db::rls::enrich_user_context(&mut tx, &ctx).await?;
    crate::db::rls::resolve_vendor_actor(&mut tx, &ctx, None).await?;
    tx.commit().await?;
    let categories = repo::list_categories(&state.pool, CategoryQuery { domain_slug: None })
        .await?
        .into_iter()
        .map(|category| VendorCategoryView {
            id: category.id.to_string(),
            name: category.name,
        })
        .collect();
    render_private(VendorProductFormPage {
        title: "Add a product".into(),
        description: "Create a product for your shop catalogue.".into(),
        categories,
    })
}

#[derive(Debug, Deserialize)]
struct VendorProductForm {
    category_id: uuid::Uuid,
    name: String,
    slug: String,
    brand: Option<String>,
    description: Option<String>,
    ingredients: Option<String>,
    usage_notes: Option<String>,
    agent_visible: Option<String>,
}

async fn create_vendor_product(
    State(state): State<AppState>,
    crate::http::extract::Authenticated(ctx): crate::http::extract::Authenticated,
    Form(form): Form<VendorProductForm>,
) -> Result<Response, ApiError> {
    let payload = crate::vendor::dto::UpsertProductRequest {
        category_id: form.category_id,
        name: form.name,
        slug: form.slug,
        brand: form.brand,
        description: form.description,
        ingredients: form.ingredients,
        usage_notes: form.usage_notes,
        attributes: serde_json::json!({}),
        agent_visible: form.agent_visible.is_some(),
    };
    payload.validate()?;
    let mut tx = state.pool.begin().await?;
    let ctx = crate::db::rls::enrich_user_context(&mut tx, &ctx).await?;
    let actor = crate::db::rls::resolve_vendor_actor(&mut tx, &ctx, None).await?;
    let product = crate::vendor::repo::create_product(&mut tx, actor.vendor_id, payload).await?;
    tx.commit().await?;
    Ok(Redirect::to(&format!("/shop/products/{}/variants", product.id)).into_response())
}

async fn vendor_product_variants(
    State(state): State<AppState>,
    crate::http::extract::Authenticated(ctx): crate::http::extract::Authenticated,
    Path(product_id): Path<uuid::Uuid>,
) -> Result<Response, ApiError> {
    let mut tx = state.pool.begin().await?;
    let ctx = crate::db::rls::enrich_user_context(&mut tx, &ctx).await?;
    let actor = crate::db::rls::resolve_vendor_actor(&mut tx, &ctx, None).await?;
    let product = sqlx::query(
        "SELECT id, name, status::text AS status FROM app.products WHERE id = $1 AND vendor_id = $2 AND deleted_at IS NULL"
    ).bind(product_id).bind(actor.vendor_id).fetch_optional(&mut *tx).await?.ok_or(ApiError::NotFound)?;
    let rows = sqlx::query(
        "SELECT id, sku, label, price_ugx, stock_qty, reserved_qty, is_active
         FROM app.product_variants WHERE product_id = $1 AND vendor_id = $2 ORDER BY created_at",
    )
    .bind(product_id)
    .bind(actor.vendor_id)
    .fetch_all(&mut *tx)
    .await?;
    tx.commit().await?;
    let variants = rows
        .into_iter()
        .map(|row| VendorVariantRow {
            id: row.get::<uuid::Uuid, _>("id").to_string(),
            sku: row.get("sku"),
            label: row.get("label"),
            price: format!("UGX {}", row.get::<i64, _>("price_ugx")),
            stock: row.get::<i32, _>("stock_qty").to_string(),
            reserved: row.get::<i32, _>("reserved_qty").to_string(),
            active: row.get("is_active"),
        })
        .collect();
    render_private(VendorVariantsPage {
        title: "Product variants".into(),
        description: "Add pack sizes, prices and opening stock.".into(),
        product_id: product.get::<uuid::Uuid, _>("id").to_string(),
        product_name: product.get("name"),
        product_status: product.get("status"),
        variants,
    })
}

#[derive(Debug, Deserialize)]
struct VendorVariantForm {
    sku: String,
    label: String,
    price_ugx: i64,
    compare_at_ugx: Option<i64>,
    stock_qty: i32,
    low_stock_threshold: i32,
    weight_grams: Option<i32>,
    barcode: Option<String>,
    expiry_date: Option<chrono::NaiveDate>,
    batch_number: Option<String>,
    is_active: Option<String>,
}

async fn create_vendor_variant(
    State(state): State<AppState>,
    crate::http::extract::Authenticated(ctx): crate::http::extract::Authenticated,
    Path(product_id): Path<uuid::Uuid>,
    Form(form): Form<VendorVariantForm>,
) -> Result<Response, ApiError> {
    let payload = crate::vendor::dto::UpsertVariantRequest {
        sku: form.sku,
        label: form.label,
        price_ugx: form.price_ugx,
        compare_at_ugx: form.compare_at_ugx,
        stock_qty: form.stock_qty,
        low_stock_threshold: form.low_stock_threshold,
        weight_grams: form.weight_grams,
        barcode: form.barcode,
        expiry_date: form.expiry_date,
        batch_number: form.batch_number,
        is_active: form.is_active.is_some(),
    };
    payload.validate()?;
    let mut tx = state.pool.begin().await?;
    let ctx = crate::db::rls::enrich_user_context(&mut tx, &ctx).await?;
    let actor = crate::db::rls::resolve_vendor_actor(&mut tx, &ctx, None).await?;
    crate::vendor::repo::upsert_variant(&mut tx, actor.vendor_id, product_id, None, payload)
        .await?;
    tx.commit().await?;
    Ok(Redirect::to(&format!("/shop/products/{product_id}/variants")).into_response())
}

async fn submit_vendor_product(
    State(state): State<AppState>,
    crate::http::extract::Authenticated(ctx): crate::http::extract::Authenticated,
    Path(product_id): Path<uuid::Uuid>,
) -> Result<Response, ApiError> {
    let mut tx = state.pool.begin().await?;
    let ctx = crate::db::rls::enrich_user_context(&mut tx, &ctx).await?;
    let actor = crate::db::rls::resolve_vendor_actor(&mut tx, &ctx, None).await?;
    crate::vendor::repo::set_product_status(&mut tx, actor.vendor_id, product_id, "pending_review")
        .await?;
    tx.commit().await?;
    Ok(Redirect::to("/shop/products").into_response())
}

async fn help_placeholder() -> Result<Response, ApiError> {
    render(HelpPage {
        title: "Help and support".into(),
        description: "Guidance for shopping, payments, orders and consultations on Hygienic."
            .into(),
    })
}
async fn shop_portal(
    State(state): State<AppState>,
    crate::http::extract::OptionalAuth(optional): crate::http::extract::OptionalAuth,
) -> Result<Response, ApiError> {
    let Some(ctx) = optional else {
        return render(MessagePage {
            title: "For shops".into(),
            description: "Hygienic shop portal.".into(),
            heading: "Manage your shop on Hygienic".into(),
            message: "Sign in to view your shop workspace.".into(),
            action_href: "/sign-in?next=%2Fshop".into(),
            action_label: "Sign in".into(),
        });
    };
    let user_id = ctx.user_id().ok_or(ApiError::Unauthorized)?;
    let mut tx = state.pool.begin().await?;
    let ctx = crate::db::rls::enrich_user_context(&mut tx, &ctx).await?;
    crate::db::rls::set_request_context(&mut tx, &ctx).await?;
    let rows = sqlx::query(
        "SELECT DISTINCT v.name, v.slug::text AS slug, v.status, v.division::text AS division
         FROM app.vendors v LEFT JOIN app.vendor_members vm ON vm.vendor_id = v.id
         WHERE v.owner_user_id = $1 OR vm.user_id = $1 ORDER BY v.name",
    )
    .bind(user_id)
    .fetch_all(&mut *tx)
    .await?;
    tx.commit().await?;
    let vendors = rows
        .into_iter()
        .map(|row| {
            let status: String = row.get("status");
            let status = match status.as_str() {
                "pending_review" => "Under review",
                "approved" => "Active",
                "suspended" => "Suspended",
                "rejected" => "Not approved",
                "closed" => "Closed",
                _ => "Status unavailable",
            }
            .to_string();
            VendorSummaryView {
                name: row.get("name"),
                slug: row.get("slug"),
                status,
                division: row.get("division"),
                href: "/shop/dashboard".into(),
            }
        })
        .collect();
    let mut response = render(ShopPortalPage {
        title: "Your shop workspace".into(),
        description: "Manage your Hygienic shop.".into(),
        vendors,
    })?;
    response
        .headers_mut()
        .insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    Ok(response)
}

async fn shopfront(
    State(state): State<AppState>,
    Path(vendor_slug): Path<String>,
) -> Result<Response, ApiError> {
    let row = sqlx::query(
        "SELECT name, COALESCE(tagline, '') AS tagline, COALESCE(description, '') AS description,
                division::text AS division
         FROM app.vendors WHERE slug::text = $1 AND status = 'approved' AND deleted_at IS NULL",
    )
    .bind(&vendor_slug)
    .fetch_optional(&state.pool)
    .await?
    .ok_or(ApiError::NotFound)?;
    let products = repo::search_products(
        &state.pool,
        ProductSearchQuery {
            q: None,
            category: None,
            domain: None,
            vendor: Some(vendor_slug),
            limit: 48,
            offset: 0,
        },
    )
    .await?;
    render(ShopPage {
        title: row.get("name"),
        description: "Products from an approved Hygienic shop.".into(),
        name: row.get("name"),
        tagline: row.get("tagline"),
        shop_description: row.get("description"),
        division: row.get("division"),
        products: products
            .items
            .into_iter()
            .map(|product| product_card(&state, product))
            .collect(),
    })
}

fn mask_payer_phone(phone: &str) -> String {
    let digits: String = phone.chars().filter(char::is_ascii_digit).collect();
    if digits.len() < 6 {
        return "••••".into();
    }
    format!("+{} ••• ••{}", &digits[..3], &digits[digits.len() - 2..])
}

fn product_card(state: &AppState, p: crate::catalogue::dto::ProductCardDto) -> ProductCard {
    let storage = format!(
        "{}/storage/v1/object/public/product-media/",
        state
            .settings
            .auth
            .supabase_url
            .as_str()
            .trim_end_matches('/')
    );
    ProductCard {
        name: p.name,
        brand: p.brand.unwrap_or_default(),
        vendor_name: p.vendor_name,
        price: format!("UGX {}", p.price_ugx),
        href: format!("/p/{}/{}", p.vendor_slug, p.product_slug),
        image_url: p
            .image_key
            .map(|key| format!("{}{}", storage, key))
            .unwrap_or_default(),
        availability: if p.available_qty <= 0 {
            "Out of stock".into()
        } else if p.available_qty <= 5 {
            format!("Only {} left", p.available_qty)
        } else {
            "In stock".into()
        },
    }
}

fn render_private<T: hygienic_web::PageTemplate>(page: T) -> Result<Response, ApiError> {
    let mut response = render(page)?;
    response
        .headers_mut()
        .insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    response.headers_mut().insert(
        header::HeaderName::from_static("x-robots-tag"),
        HeaderValue::from_static("noindex, nofollow"),
    );
    Ok(response)
}

fn render<T: hygienic_web::PageTemplate>(page: T) -> Result<Response, ApiError> {
    let html = page
        .render_html()
        .map_err(|error| ApiError::Internal(anyhow::anyhow!(error)))?;
    let mut response = Html(html).into_response();
    let storage_origin = std::env::var("SUPABASE_URL")
        .ok()
        .and_then(|value| url::Url::parse(&value).ok())
        .map(|url| url.origin().ascii_serialization())
        .unwrap_or_else(|| "'self'".into());
    let mut policy = format!(
        "default-src 'self'; script-src 'self'; style-src 'self'; img-src 'self' {storage_origin} data:; font-src 'self'; connect-src 'self'; form-action 'self'; frame-ancestors 'none'; base-uri 'none'; object-src 'none'"
    );
    if std::env::var("APP_ENV").as_deref() == Ok("production") {
        policy.push_str("; upgrade-insecure-requests");
        response.headers_mut().insert(
            header::HeaderName::from_static("strict-transport-security"),
            HeaderValue::from_static("max-age=31536000; includeSubDomains"),
        );
    }
    if let Ok(value) = HeaderValue::from_str(&policy) {
        response.headers_mut().insert(
            header::HeaderName::from_static("content-security-policy"),
            value,
        );
    }
    response.headers_mut().insert(
        header::HeaderName::from_static("permissions-policy"),
        HeaderValue::from_static("camera=(), microphone=(), geolocation=(), payment=()"),
    );
    response.headers_mut().insert(
        header::HeaderName::from_static("cross-origin-opener-policy"),
        HeaderValue::from_static("same-origin"),
    );
    Ok(response)
}

#[cfg(test)]
mod web_tests {
    use super::safe_next;

    #[test]
    fn next_path_is_local_and_cannot_escape_origin() {
        assert_eq!(safe_next(Some("/account/orders")), "/account/orders");
        assert_eq!(safe_next(Some("https://evil.example")), "/account");
        assert_eq!(safe_next(Some("//evil.example/path")), "/account");
        assert_eq!(safe_next(Some("/\\\\evil.example")), "/account");
        assert_eq!(
            safe_next(Some("/account\\r\\nLocation: https://evil.example")),
            "/account"
        );
    }
}
