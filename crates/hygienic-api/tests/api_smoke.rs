use axum::{
    body::{to_bytes, Body},
    http::{Request, StatusCode},
};
use hygienic_api::{
    app::build_router,
    config::{
        AppSettings, AuthSettings, DatabaseSettings, SecuritySettings, ServerSettings, Settings,
    },
};
use secrecy::SecretString;
use sqlx::postgres::PgPoolOptions;
use tower::ServiceExt;
use url::Url;

// CI supplies the DSN after rotating the local runtime role's password.
fn test_database_url() -> String {
    std::env::var("DATABASE_URL")
        .unwrap_or_else(|_| "postgresql://hygienic_app:test@127.0.0.1:54322/postgres".to_owned())
}

fn test_settings() -> Settings {
    std::env::set_var(
        "CONTENT_ENCRYPTION_KEY_V1",
        "BwcHBwcHBwcHBwcHBwcHBwcHBwcHBwcHBwcHBwcHBwc=",
    );
    Settings {
        app: AppSettings {
            env: "test".into(),
            base_url: Url::parse("http://localhost:3000").unwrap(),
            allowed_origins: vec!["http://localhost:3000".into()],
        },
        server: ServerSettings { port: 8080 },
        database: DatabaseSettings {
            url: SecretString::new(test_database_url().into()),
            max_connections: 1,
            acquire_timeout_seconds: 1,
        },
        auth: AuthSettings {
            supabase_url: Url::parse("https://project.supabase.co").unwrap(),
            jwt_secret: Some(SecretString::new("local-test-secret".into())),
            jwt_audience: Some("authenticated".into()),
            jwt_issuer: None,
        },
        security: SecuritySettings {
            proxy_signing_key: None,
            idempotency_ttl_hours: 24,
            quote_ttl_minutes: 10,
            pending_payment_expiry_minutes: 15,
            max_checkout_lines: 100,
            max_order_ugx_without_agent_confirmation: 0,
        },
    }
}

#[tokio::test]
async fn health_endpoint_returns_process_liveness() {
    let pool = PgPoolOptions::new()
        .connect_lazy(&test_database_url())
        .unwrap();
    let app = build_router(test_settings(), pool);
    let response = app
        .oneshot(
            Request::builder()
                .uri("/healthz")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK);

    let body = to_bytes(response.into_body(), 1024).await.unwrap();
    let value: serde_json::Value = serde_json::from_slice(&body).unwrap();
    assert_eq!(value["status"], "ok");
}

#[tokio::test]
async fn private_cart_route_rejects_anonymous_requests() {
    let pool = PgPoolOptions::new()
        .connect_lazy(&test_database_url())
        .unwrap();
    let app = build_router(test_settings(), pool);
    let response = app
        .oneshot(
            Request::builder()
                .uri("/v1/cart")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
}
