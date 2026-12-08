use chrono::Utc;
use hygienic_api::{
    auth::jwt::{verify_supabase_jwt, SupabaseClaims},
    config::AuthSettings,
};
use jsonwebtoken::{encode, Algorithm, EncodingKey, Header};
use secrecy::SecretString;
use serde_json::json;
use url::Url;
use uuid::Uuid;

fn settings() -> AuthSettings {
    AuthSettings {
        supabase_url: Url::parse("https://project.supabase.co").unwrap(),
        jwt_secret: Some(SecretString::new(
            "local-test-jwt-secret-with-adequate-length".into(),
        )),
        jwt_audience: Some("authenticated".into()),
        jwt_issuer: Some("https://project.supabase.co/auth/v1".into()),
    }
}

fn token(role: &str, exp: i64) -> String {
    let claims = SupabaseClaims {
        sub: Uuid::new_v4(),
        aud: json!("authenticated"),
        exp,
        iat: Some(Utc::now().timestamp()),
        iss: Some("https://project.supabase.co/auth/v1".into()),
        phone: None,
        email: None,
        role: Some(role.into()),
    };
    encode(
        &Header::new(Algorithm::HS256),
        &claims,
        &EncodingKey::from_secret(b"local-test-jwt-secret-with-adequate-length"),
    )
    .unwrap()
}

#[test]
fn accepts_a_valid_supabase_user_token() {
    let jwt = token("authenticated", Utc::now().timestamp() + 300);
    assert!(verify_supabase_jwt(&jwt, &settings()).is_ok());
}

#[test]
fn rejects_expired_tokens() {
    let jwt = token("authenticated", Utc::now().timestamp() - 10);
    assert!(verify_supabase_jwt(&jwt, &settings()).is_err());
}

#[test]
fn rejects_service_role_tokens() {
    let jwt = token("service_role", Utc::now().timestamp() + 300);
    assert!(verify_supabase_jwt(&jwt, &settings()).is_err());
}

#[test]
fn rejects_tampered_signatures() {
    let jwt = token("authenticated", Utc::now().timestamp() + 300);
    let tampered = format!("{}x", jwt);
    assert!(verify_supabase_jwt(&tampered, &settings()).is_err());
}
