use sha2::{Digest, Sha256};
use sqlx::PgPool;
use uuid::Uuid;

use crate::{
    auth::context::{Actor, RequestContext},
    error::ApiError,
    http::extract::AgentAuthenticated,
};

pub fn hash_token(token: &str) -> Vec<u8> {
    Sha256::digest(token.as_bytes()).to_vec()
}

/// Resolves an agent bearer token. This is the only place the API uses a
/// system-scoped transaction, and it reads nothing except app.agents.
pub async fn authenticate_agent(
    pool: &PgPool,
    token: &str,
    request_id: Uuid,
) -> Result<AgentAuthenticated, ApiError> {
    let token_hash = hash_token(token);
    let mut tx = pool.begin().await?;

    sqlx::query("SELECT set_config('app.role', 'system', true)")
        .execute(&mut *tx)
        .await?;

    let row = sqlx::query!(
        r#"
        SELECT id,
               owner_user_id,
               scopes,
               per_order_limit_ugx,
               daily_limit_ugx,
               requires_confirmation,
               allowed_payment_methods,
               status,
               expires_at
        FROM app.agents
        WHERE token_hash = $1
        "#,
        token_hash
    )
    .fetch_optional(&mut *tx)
    .await?;

    let Some(agent) = row else {
        tx.rollback().await.ok();
        return Err(ApiError::Unauthorized);
    };

    if agent.status != "active" || agent.expires_at <= chrono::Utc::now() {
        tx.rollback().await.ok();
        return Err(ApiError::Unauthorized);
    }

    sqlx::query!(
        "UPDATE app.agents SET last_used_at = now() WHERE id = $1",
        agent.id
    )
    .execute(&mut *tx)
    .await?;

    tx.commit().await?;

    Ok(AgentAuthenticated {
        ctx: RequestContext {
            request_id,
            actor: Actor::Agent {
                owner_user_id: agent.owner_user_id,
                agent_id: agent.id,
                role: "shopper".to_string(),
            },
        },
        scopes: agent.scopes,
        per_order_limit_ugx: agent.per_order_limit_ugx,
        requires_confirmation: agent.requires_confirmation,
        allowed_payment_methods: agent.allowed_payment_methods,
    })
}

impl AgentAuthenticated {
    pub fn require_scope(&self, scope: &str) -> Result<(), ApiError> {
        if self.scopes.iter().any(|s| s == scope) {
            Ok(())
        } else {
            Err(ApiError::Forbidden)
        }
    }
}
