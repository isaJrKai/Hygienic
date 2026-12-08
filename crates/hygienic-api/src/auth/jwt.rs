use chrono::Utc;
use jsonwebtoken::{decode, Algorithm, DecodingKey, Validation};
use secrecy::ExposeSecret;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::{config::AuthSettings, error::ApiError};

#[derive(Debug, Deserialize, Serialize)]
pub struct SupabaseClaims {
    pub sub: Uuid,
    pub aud: serde_json::Value,
    pub exp: i64,
    pub iat: Option<i64>,
    pub iss: Option<String>,
    pub phone: Option<String>,
    pub email: Option<String>,
    pub role: Option<String>,
}

pub fn verify_supabase_jwt(
    token: &str,
    settings: &AuthSettings,
) -> Result<SupabaseClaims, ApiError> {
    let secret = settings.jwt_secret.as_ref().ok_or(ApiError::Unauthorized)?;
    let mut validation = Validation::new(Algorithm::HS256);
    validation.validate_exp = true;
    if let Some(audience) = &settings.jwt_audience {
        validation.set_audience(&[audience.as_str()]);
    } else {
        validation.validate_aud = false;
    }
    if let Some(issuer) = &settings.jwt_issuer {
        validation.set_issuer(&[issuer.as_str()]);
    }
    let decoded = decode::<SupabaseClaims>(
        token,
        &DecodingKey::from_secret(secret.expose_secret().as_bytes()),
        &validation,
    )
    .map_err(|_| ApiError::Unauthorized)?;
    if decoded.claims.exp < Utc::now().timestamp() {
        return Err(ApiError::Unauthorized);
    }
    if decoded
        .claims
        .role
        .as_deref()
        .is_some_and(|role| role != "authenticated")
    {
        return Err(ApiError::Unauthorized);
    }
    Ok(decoded.claims)
}


/// Validate a Supabase access token and return its authenticated user ID.
///
/// Legacy HS256 projects may provide SUPABASE_JWT_SECRET for local verification.
/// New Supabase projects use asymmetric signing keys, so this path delegates
/// verification to the project's Auth server rather than requiring its private key.
pub async fn verify_supabase_access_token(
    token: &str,
    settings: &AuthSettings,
) -> Result<Uuid, ApiError> {
    if settings.jwt_secret.is_some() {
        return verify_supabase_jwt(token, settings).map(|claims| claims.sub);
    }

    let anon_key = std::env::var("SUPABASE_ANON_KEY")
        .ok()
        .filter(|value| !value.trim().is_empty())
        .ok_or(ApiError::Unauthorized)?;
    let endpoint = format!(
        "{}/auth/v1/user",
        settings.supabase_url.as_str().trim_end_matches('/')
    );
    let response = reqwest::Client::new()
        .get(endpoint)
        .header("apikey", anon_key)
        .bearer_auth(token)
        .timeout(std::time::Duration::from_secs(8))
        .send()
        .await
        .map_err(|_| ApiError::Unauthorized)?;

    if !response.status().is_success() {
        return Err(ApiError::Unauthorized);
    }

    #[derive(Deserialize)]
    struct AuthUser {
        id: Uuid,
    }

    let user = response
        .json::<AuthUser>()
        .await
        .map_err(|_| ApiError::Unauthorized)?;
    Ok(user.id)
}
