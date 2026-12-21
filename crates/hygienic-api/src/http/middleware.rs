use std::net::IpAddr;

use axum::{
    body::Body,
    extract::State,
    http::{Method, Request},
    middleware::Next,
    response::{IntoResponse, Response},
};
use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine};
use chrono::Utc;
use hmac::{Hmac, Mac};
use secrecy::ExposeSecret;
use sha2::Sha256;

use crate::{app::AppState, auth::context::RequestContext, error::ApiError};

type RateLimitMac = Hmac<Sha256>;

fn digest_key(secret: &str, bucket: &str, identity: &str) -> Result<Vec<u8>, ApiError> {
    let mut mac = RateLimitMac::new_from_slice(secret.as_bytes())
        .map_err(|_| ApiError::Internal(anyhow::anyhow!("rate-limit key initialisation failed")))?;
    mac.update(b"hygienic:rate-limit:v1:");
    mac.update(bucket.as_bytes());
    mac.update(&[0]);
    mac.update(identity.as_bytes());
    Ok(mac.finalize().into_bytes().to_vec())
}

async fn consume(
    state: &AppState,
    bucket: &str,
    identity: &str,
    limit: u32,
) -> Result<(), ApiError> {
    let hmac_secret = state
        .settings
        .security
        .proxy_signing_key
        .as_ref()
        .map(|key| key.expose_secret())
        .unwrap_or_else(|| state.settings.database.url.expose_secret());
    let key = digest_key(hmac_secret, bucket, identity)?;

    let (count, retry_after): (i32, i32) = sqlx::query_as(
        r#"
        INSERT INTO app.api_rate_limit_windows
          (bucket, bucket_key, window_started_at, request_count, expires_at)
        VALUES
          ($1, $2, date_trunc('minute', now()), 1,
           date_trunc('minute', now()) + interval '2 minutes')
        ON CONFLICT (bucket, bucket_key, window_started_at)
        DO UPDATE SET
          request_count = LEAST(app.api_rate_limit_windows.request_count + 1, 2147483647)
        RETURNING
          request_count,
          GREATEST(
            1,
            CEIL(EXTRACT(EPOCH FROM
              (window_started_at + interval '1 minute' - now())
            ))::integer
          ) AS retry_after
        "#,
    )
    .bind(bucket)
    .bind(&key)
    .fetch_one(&state.pool)
    .await?;

    if count > limit as i32 {
        return Err(ApiError::RateLimited {
            retry_after_seconds: retry_after.max(1) as u64,
            limit,
        });
    }

    Ok(())
}

fn verify_client_ip_attestation(
    key: &str,
    ip: &str,
    timestamp: i64,
    signature: &str,
    now: i64,
) -> bool {
    if ip.parse::<IpAddr>().is_err() || now.abs_diff(timestamp) > 120 {
        return false;
    }
    let Ok(signature) = URL_SAFE_NO_PAD.decode(signature) else {
        return false;
    };
    let Ok(mut mac) = RateLimitMac::new_from_slice(key.as_bytes()) else {
        return false;
    };
    mac.update(format!("hygienic:proxy-ip:v1:{ip}:{timestamp}").as_bytes());
    mac.verify_slice(&signature).is_ok()
}

fn attested_client_ip(request: &Request<Body>, state: &AppState) -> Option<String> {
    let key = state.settings.security.proxy_signing_key.as_ref()?;
    let ip = request
        .headers()
        .get("x-hygienic-client-ip")?
        .to_str()
        .ok()?
        .trim();
    ip.parse::<IpAddr>().ok()?;
    let timestamp = request
        .headers()
        .get("x-hygienic-client-timestamp")?
        .to_str()
        .ok()?
        .parse::<i64>()
        .ok()?;
    let signature = request
        .headers()
        .get("x-hygienic-client-signature")?
        .to_str()
        .ok()?;
    verify_client_ip_attestation(
        key.expose_secret(),
        ip,
        timestamp,
        signature,
        Utc::now().timestamp(),
    )
    .then(|| ip.to_string())
}

fn trusted_client_ip(request: &Request<Body>, state: &AppState) -> String {
    if let Some(ip) = attested_client_ip(request, state) {
        return ip;
    }

    // Render's ingress provides the originating client address first in
    // X-Forwarded-For. Do not choose later proxy hops or trust a right-most
    // address that could be appended by a caller-controlled proxy.
    request
        .headers()
        .get("x-forwarded-for")
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.split(',').next())
        .and_then(|candidate| candidate.trim().parse::<IpAddr>().ok())
        .map(|value| value.to_string())
        .unwrap_or_else(|| "unresolved-client".to_string())
}

fn is_api_path(path: &str) -> bool {
    path.starts_with("/v1/") || path.starts_with("/agent/v1/")
}

fn anonymous_route_policy(method: &Method, path: &str) -> (&'static str, u32) {
    if path == "/v1/catalogue/search" {
        return ("anonymous:catalogue-search", 300);
    }
    if path.ends_with("/slots") {
        return ("anonymous:availability-slots", 180);
    }
    if method == Method::GET || method == Method::HEAD {
        return ("anonymous:read", 6000);
    }
    ("anonymous:write", 180)
}

pub async fn anonymous_rate_limit(
    State(state): State<AppState>,
    request: Request<Body>,
    next: Next,
) -> Response {
    let path = request.uri().path();
    if !is_api_path(path) || path == "/healthz" || path == "/readyz" {
        return next.run(request).await;
    }

    let client_ip = trusted_client_ip(&request, &state);
    let (route_bucket, route_limit) = anonymous_route_policy(request.method(), path);

    let global = consume(&state, "anonymous:global", &client_ip, 1200).await;
    if let Err(error) = global {
        return error.into_response();
    }

    if let Err(error) = consume(&state, route_bucket, &client_ip, route_limit).await {
        return error.into_response();
    }

    next.run(request).await
}

fn authenticated_route_policy(method: &Method, path: &str) -> (&'static str, u32) {
    if path.starts_with("/v1/admin/") {
        return ("admin-actions", 12);
    }
    if path == "/v1/checkout" {
        return ("commerce-write", 12);
    }
    if path.starts_with("/v1/quotes") {
        return if method == Method::GET {
            ("quote-read", 60)
        } else {
            ("commerce-write", 12)
        };
    }
    if path.contains("/messages") {
        return if method == Method::GET {
            ("consultation-read", 90)
        } else {
            ("consultation-message-write", 24)
        };
    }
    if path.starts_with("/v1/bookings") || path.starts_with("/v1/service-appointments") {
        return if method == Method::GET {
            ("booking-read", 120)
        } else {
            ("booking-write", 20)
        };
    }
    if path.starts_with("/agent/v1/checkout") || path.starts_with("/agent/v1/quotes") {
        return ("agent-commerce-write", 10);
    }
    if method == Method::GET || method == Method::HEAD {
        ("account-read", 180)
    } else {
        ("account-write", 40)
    }
}

pub async fn authenticated_rate_limit(
    state: &AppState,
    context: &RequestContext,
    method: &Method,
    path: &str,
) -> Result<(), ApiError> {
    let (family, limit) = authenticated_route_policy(method, path);
    let owner_id = context.user_id().ok_or(ApiError::Unauthorized)?;

    consume(
        state,
        &format!("authenticated:{family}:owner"),
        &owner_id.to_string(),
        limit,
    )
    .await?;

    if let Some(agent_id) = context.agent_id() {
        // Limit both the agent credential and its owning account so creating
        // multiple agents cannot multiply the owner's total write allowance.
        consume(
            state,
            &format!("authenticated:{family}:agent"),
            &agent_id.to_string(),
            limit,
        )
        .await?;
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn anonymous_search_has_a_route_specific_ceiling() {
        assert_eq!(
            anonymous_route_policy(&Method::GET, "/v1/catalogue/search"),
            ("anonymous:catalogue-search", 300)
        );
    }

    #[test]
    fn consultation_messages_are_more_restricted_than_reads() {
        assert_eq!(
            authenticated_route_policy(&Method::POST, "/v1/bookings/id/messages"),
            ("consultation-message-write", 24)
        );
        assert_eq!(
            authenticated_route_policy(&Method::GET, "/v1/bookings/id/messages"),
            ("consultation-read", 90)
        );
    }

    #[test]
    fn checkout_is_more_restricted_than_general_writes() {
        assert_eq!(
            authenticated_route_policy(&Method::POST, "/v1/checkout"),
            ("commerce-write", 12)
        );
        assert_eq!(
            authenticated_route_policy(&Method::POST, "/v1/addresses"),
            ("account-write", 40)
        );
    }

    #[test]
    fn signed_client_ip_requires_a_valid_recent_attestation() {
        let key = "0123456789abcdef".repeat(4);
        let ip = "203.0.113.42";
        let timestamp = 1_800_000_000_i64;
        let mut mac = RateLimitMac::new_from_slice(key.as_bytes()).unwrap();
        mac.update(format!("hygienic:proxy-ip:v1:{ip}:{timestamp}").as_bytes());
        let signature = URL_SAFE_NO_PAD.encode(mac.finalize().into_bytes());

        assert!(verify_client_ip_attestation(
            &key,
            ip,
            timestamp,
            &signature,
            timestamp + 60
        ));
        assert!(!verify_client_ip_attestation(
            &key,
            ip,
            timestamp,
            &signature,
            timestamp + 121
        ));
        assert!(!verify_client_ip_attestation(
            &key,
            "not-an-ip",
            timestamp,
            &signature,
            timestamp
        ));
        assert!(!verify_client_ip_attestation(
            &key,
            "203.0.113.43",
            timestamp,
            &signature,
            timestamp
        ));
    }

    #[test]
    fn digest_key_is_stable_and_scoped_to_bucket() {
        let first = digest_key("test-secret", "bucket-a", "identity").unwrap();
        let second = digest_key("test-secret", "bucket-a", "identity").unwrap();
        let other_bucket = digest_key("test-secret", "bucket-b", "identity").unwrap();
        assert_eq!(first, second);
        assert_ne!(first, other_bucket);
        assert_eq!(first.len(), 32);
    }
}
