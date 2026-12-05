use sqlx::{Postgres, Transaction};
use uuid::Uuid;
use crate::{auth::context::{Actor, RequestContext}, error::ApiError};

pub async fn set_request_context(tx: &mut Transaction<'_, Postgres>, ctx: &RequestContext) -> Result<(), ApiError> {
    let (user_id, role, vendor_id, specialist_id, agent_id): (Option<Uuid>, String, Option<Uuid>, Option<Uuid>, Option<Uuid>) =
        match &ctx.actor {
            Actor::Anonymous => (None, "anonymous".into(), None, None, None),
            Actor::User { user_id, role, vendor_id, specialist_id } =>
                (Some(*user_id), role.clone().unwrap_or_else(|| "shopper".into()), *vendor_id, *specialist_id, None),
            Actor::Agent { owner_user_id, agent_id, role } =>
                (Some(*owner_user_id), role.clone(), None, None, Some(*agent_id)),
            Actor::System => (None, "system".into(), None, None, None),
        };

    sqlx::query(r#"
        SELECT
          set_config('app.user_id', $1, true),
          set_config('app.role', $2, true),
          set_config('app.vendor_id', $3, true),
          set_config('app.specialist_id', $4, true),
          set_config('app.agent_id', $5, true),
          set_config('app.request_id', $6, true)
    "#)
    .bind(user_id.map(|v| v.to_string()).unwrap_or_default())
    .bind(role)
    .bind(vendor_id.map(|v| v.to_string()).unwrap_or_default())
    .bind(specialist_id.map(|v| v.to_string()).unwrap_or_default())
    .bind(agent_id.map(|v| v.to_string()).unwrap_or_default())
    .bind(ctx.request_id.to_string())
    .execute(&mut **tx).await?;
    Ok(())
}

pub async fn enrich_user_context(tx: &mut Transaction<'_, Postgres>, ctx: &RequestContext) -> Result<RequestContext, ApiError> {
    let Some(user_id) = ctx.user_id() else { return Ok(ctx.clone()); };

    // Establish the authenticated subject before querying profile/membership tables under RLS.
    set_request_context(tx, ctx).await?;
    let row = sqlx::query!(
        r#"
        SELECT p.role::text AS role,
          (SELECT vm.vendor_id FROM app.vendor_members vm WHERE vm.user_id = p.id ORDER BY vm.created_at LIMIT 1) AS "vendor_id?",
          (SELECT s.id FROM app.specialists s WHERE s.user_id = p.id LIMIT 1) AS "specialist_id?"
        FROM app.profiles p
        WHERE p.id = $1 AND p.status = 'active'
        "#, user_id
    ).fetch_optional(&mut **tx).await?.ok_or(ApiError::Unauthorized)?;

    match &ctx.actor {
        Actor::User { .. } => Ok(RequestContext {
            request_id: ctx.request_id,
            actor: Actor::User { user_id, role: Some(row.role), vendor_id: row.vendor_id, specialist_id: row.specialist_id },
        }),
        Actor::Agent { agent_id, .. } => Ok(RequestContext {
            request_id: ctx.request_id,
            actor: Actor::Agent { owner_user_id: user_id, agent_id: *agent_id, role: row.role },
        }),
        _ => Ok(ctx.clone()),
    }
}
