use axum::{
    async_trait,
    extract::FromRequestParts,
    http::{header, request::Parts, Method},
};
use uuid::Uuid;

use crate::{
    app::AppState,
    auth::{
        agent::authenticate_agent,
        context::{Actor, RequestContext},
        jwt::verify_supabase_access_token,
    },
    error::ApiError,
};

/// Any signed-in Supabase user.
pub struct Authenticated(pub RequestContext);

#[async_trait]
impl FromRequestParts<AppState> for Authenticated {
    type Rejection = ApiError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        let token = bearer_or_session(parts, state)?;

        if token.starts_with("hyg_agent_") {
            return Err(ApiError::Forbidden);
        }

        let user_id = verify_supabase_access_token(&token, &state.settings.auth).await?;

        let context = RequestContext {
            request_id: request_id_from_headers(parts),
            actor: Actor::User {
                user_id,
                role: None,
                vendor_id: None,
                specialist_id: None,
            },
        };
        crate::http::middleware::authenticated_rate_limit(
            state,
            &context,
            &parts.method,
            parts.uri.path(),
        )
        .await?;
        Ok(Self(context))
    }
}

pub struct OptionalAuth(pub Option<RequestContext>);

#[async_trait]
impl FromRequestParts<AppState> for OptionalAuth {
    type Rejection = ApiError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        if parts.headers.contains_key(header::AUTHORIZATION)
            || cookie_value(parts, "hyg_at").is_some()
        {
            Authenticated::from_request_parts(parts, state)
                .await
                .map(|a| OptionalAuth(Some(a.0)))
        } else {
            Ok(OptionalAuth(None))
        }
    }
}

/// An AI agent acting for its owner. The token is a Hygienic-issued secret,
/// never a Supabase JWT.
pub struct AgentAuthenticated {
    pub ctx: RequestContext,
    pub scopes: Vec<String>,
    pub per_order_limit_ugx: i64,
    pub requires_confirmation: bool,
    pub allowed_payment_methods: Vec<String>,
}

#[async_trait]
impl FromRequestParts<AppState> for AgentAuthenticated {
    type Rejection = ApiError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        let token = bearer(parts)?;

        if !token.starts_with("hyg_agent_") {
            return Err(ApiError::Unauthorized);
        }

        let request_id = request_id_from_headers(parts);
        let agent = authenticate_agent(&state.pool, &token, request_id).await?;
        crate::http::middleware::authenticated_rate_limit(
            state,
            &agent.ctx,
            &parts.method,
            parts.uri.path(),
        )
        .await?;

        Ok(agent)
    }
}

/// Signed-in user who must be an active member of a vendor team.
pub struct VendorActor {
    pub ctx: RequestContext,
    pub vendor_id: Uuid,
}

/// Signed-in user who must own an approved or pending specialist profile.
pub struct SpecialistActor {
    pub ctx: RequestContext,
    pub specialist_id: Uuid,
}

/// Signed-in user with an administrative role.
pub struct AdminActor {
    pub ctx: RequestContext,
    pub role: String,
}

pub struct IdempotencyKey(pub Option<String>);

#[async_trait]
impl<S> FromRequestParts<S> for IdempotencyKey
where
    S: Send + Sync,
{
    type Rejection = ApiError;

    async fn from_request_parts(parts: &mut Parts, _: &S) -> Result<Self, Self::Rejection> {
        let key = parts
            .headers
            .get("idempotency-key")
            .and_then(|v| v.to_str().ok())
            .map(str::trim)
            .filter(|v| !v.is_empty())
            .map(ToOwned::to_owned);

        if let Some(ref k) = key {
            if k.len() < 8 || k.len() > 128 {
                return Err(ApiError::Validation(
                    "Idempotency-Key must be between 8 and 128 characters".to_string(),
                ));
            }
            if !k
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
            {
                return Err(ApiError::Validation(
                    "Idempotency-Key may contain only letters, digits, hyphen and underscore"
                        .to_string(),
                ));
            }
        }

        Ok(Self(key))
    }
}

/// Optional vendor selection header for users who belong to several vendors.
pub struct VendorSelection(pub Option<Uuid>);

#[async_trait]
impl<S> FromRequestParts<S> for VendorSelection
where
    S: Send + Sync,
{
    type Rejection = ApiError;

    async fn from_request_parts(parts: &mut Parts, _: &S) -> Result<Self, Self::Rejection> {
        let value = parts
            .headers
            .get("x-hygienic-vendor-id")
            .and_then(|v| v.to_str().ok())
            .map(str::trim)
            .filter(|v| !v.is_empty());

        match value {
            None => Ok(Self(None)),
            Some(raw) => Uuid::parse_str(raw).map(|id| Self(Some(id))).map_err(|_| {
                ApiError::Validation("X-Hygienic-Vendor-Id must be a UUID".to_string())
            }),
        }
    }
}

fn bearer_or_session(parts: &Parts, state: &AppState) -> Result<String, ApiError> {
    if parts.headers.contains_key(header::AUTHORIZATION) {
        return bearer(parts);
    }
    let token = cookie_value(parts, "hyg_at").ok_or(ApiError::Unauthorized)?;
    if !matches!(parts.method, Method::GET | Method::HEAD | Method::OPTIONS) {
        let csrf_cookie = cookie_value(parts, "hyg_csrf").ok_or(ApiError::Unauthorized)?;
        let csrf_header = parts
            .headers
            .get("x-csrf-token")
            .and_then(|value| value.to_str().ok());
        let csrf_key = crate::csrf::key_from_env().map_err(|_| ApiError::Forbidden)?;
        let header_matches =
            csrf_header.is_some_and(|value| crate::csrf::verify(&csrf_key, &csrf_cookie, value));
        let expected_origin = state.settings.app.base_url.origin().ascii_serialization();
        let origin_matches = parts
            .headers
            .get(header::ORIGIN)
            .and_then(|value| value.to_str().ok())
            .is_some_and(|origin| origin == expected_origin);
        let referer_matches = parts
            .headers
            .get(header::REFERER)
            .and_then(|value| value.to_str().ok())
            .and_then(|value| url::Url::parse(value).ok())
            .is_some_and(|url| url.origin().ascii_serialization() == expected_origin);
        if !header_matches && !origin_matches && !referer_matches {
            return Err(ApiError::Forbidden);
        }
    }
    Ok(token)
}

fn cookie_value(parts: &Parts, name: &str) -> Option<String> {
    parts
        .headers
        .get(header::COOKIE)?
        .to_str()
        .ok()?
        .split(';')
        .find_map(|pair| {
            let (key, value) = pair.trim().split_once('=')?;
            (key == name && !value.is_empty()).then(|| value.to_string())
        })
}

fn bearer(parts: &Parts) -> Result<String, ApiError> {
    parts
        .headers
        .get(header::AUTHORIZATION)
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.strip_prefix("Bearer "))
        .map(|v| v.trim().to_string())
        .filter(|v| !v.is_empty())
        .ok_or(ApiError::Unauthorized)
}

fn request_id_from_headers(parts: &Parts) -> Uuid {
    parts
        .headers
        .get("x-request-id")
        .and_then(|v| v.to_str().ok())
        .and_then(|s| Uuid::parse_str(s).ok())
        .unwrap_or_else(Uuid::new_v4)
}
