use axum::{
    async_trait,
    extract::{FromRequestParts, State},
    http::{header, request::Parts},
};
use uuid::Uuid;

use crate::{
    app::AppState,
    auth::{context::{Actor, RequestContext}, jwt::verify_supabase_jwt},
    error::ApiError,
};

pub struct Authenticated(pub RequestContext);

#[async_trait]
impl FromRequestParts<AppState> for Authenticated {
    type Rejection = ApiError;

    async fn from_request_parts(parts: &mut Parts, State(state): &State<AppState>) -> Result<Self, Self::Rejection> {
        let value = parts.headers.get(header::AUTHORIZATION)
            .and_then(|v| v.to_str().ok()).ok_or(ApiError::Unauthorized)?;
        let token = value.strip_prefix("Bearer ").ok_or(ApiError::Unauthorized)?;
        if token.is_empty() { return Err(ApiError::Unauthorized); }
        let claims = verify_supabase_jwt(token, &state.settings.auth)?;
        let request_id = request_id_from_headers(parts);
        Ok(Self(RequestContext {
            request_id,
            actor: Actor::User { user_id: claims.sub, role: None, vendor_id: None, specialist_id: None },
        }))
    }
}

pub struct OptionalAuth(pub Option<RequestContext>);

#[async_trait]
impl FromRequestParts<AppState> for OptionalAuth {
    type Rejection = ApiError;
    async fn from_request_parts(parts: &mut Parts, state: &State<AppState>) -> Result<Self, Self::Rejection> {
        match parts.headers.get(header::AUTHORIZATION) {
            Some(_) => Authenticated::from_request_parts(parts, state).await.map(|value| Self(Some(value.0))),
            None => Ok(Self(None)),
        }
    }
}

pub struct IdempotencyKey(pub Option<String>);

#[async_trait]
impl<S> FromRequestParts<S> for IdempotencyKey where S: Send + Sync {
    type Rejection = ApiError;
    async fn from_request_parts(parts: &mut Parts, _: &S) -> Result<Self, Self::Rejection> {
        let key = parts.headers.get("idempotency-key")
            .and_then(|v| v.to_str().ok()).map(str::trim).filter(|v| !v.is_empty()).map(ToOwned::to_owned);
        if let Some(value) = &key {
            if !(8..=128).contains(&value.len()) {
                return Err(ApiError::Validation("Idempotency-Key must be between 8 and 128 characters".into()));
            }
        }
        Ok(Self(key))
    }
}

fn request_id_from_headers(parts: &Parts) -> Uuid {
    parts.headers.get("x-request-id").and_then(|v| v.to_str().ok())
        .and_then(|value| Uuid::parse_str(value).ok()).unwrap_or_else(Uuid::new_v4)
}
