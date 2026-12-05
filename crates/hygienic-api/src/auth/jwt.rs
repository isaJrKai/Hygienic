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
        &DecodingKey::from_secret(settings.jwt_secret.expose_secret().as_bytes()),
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
