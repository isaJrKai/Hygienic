use crate::{auth::context::RequestContext, error::ApiError};
use sha2::{Digest, Sha256};
use sqlx::{Postgres, Transaction};

pub fn request_hash(bytes: &[u8]) -> Vec<u8> {
    Sha256::digest(bytes).to_vec()
}

fn scope_for(ctx: &RequestContext) -> Result<String, ApiError> {
    if let Some(agent_id) = ctx.agent_id() {
        return Ok(format!("agent:{agent_id}"));
    }
    if let Some(user_id) = ctx.user_id() {
        return Ok(format!("user:{user_id}"));
    }
    Err(ApiError::Unauthorized)
}

pub async fn reserve(
    tx: &mut Transaction<'_, Postgres>,
    ctx: &RequestContext,
    key: &str,
    hash: &[u8],
) -> Result<Option<serde_json::Value>, ApiError> {
    let scope = scope_for(ctx)?;
    let inserted = sqlx::query!(
        "INSERT INTO app.idempotency_keys (scope, key, request_hash) VALUES ($1, $2, $3) ON CONFLICT (scope, key) DO NOTHING",
        scope, key, hash
    ).execute(&mut **tx).await?;
    if inserted.rows_affected() == 1 {
        return Ok(None);
    }

    let existing = sqlx::query!(
        "SELECT request_hash, response_body FROM app.idempotency_keys WHERE scope = $1 AND key = $2 FOR UPDATE",
        scope, key
    ).fetch_optional(&mut **tx).await?.ok_or(ApiError::Conflict("idempotency record disappeared".into()))?;
    if existing.request_hash.as_slice() != hash {
        return Err(ApiError::IdempotencyConflict);
    }
    if let Some(body) = existing.response_body {
        return Ok(Some(body));
    }
    Err(ApiError::Conflict(
        "matching request is already in progress".into(),
    ))
}

pub async fn store_response(
    tx: &mut Transaction<'_, Postgres>,
    ctx: &RequestContext,
    key: &str,
    status: i16,
    body: &serde_json::Value,
) -> Result<(), ApiError> {
    let scope = scope_for(ctx)?;
    sqlx::query!(
        "UPDATE app.idempotency_keys SET response_status = $3, response_body = $4 WHERE scope = $1 AND key = $2",
        scope, key, status, body
    ).execute(&mut **tx).await?;
    Ok(())
}
