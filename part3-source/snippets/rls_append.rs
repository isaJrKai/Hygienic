use crate::http::extract::{AdminActor, SpecialistActor, VendorActor};

/// Resolves and verifies the caller's vendor membership. The selected vendor
/// must be one the user actually belongs to.
pub async fn resolve_vendor_actor(
    tx: &mut Transaction<'_, Postgres>,
    ctx: &RequestContext,
    selected: Option<Uuid>,
) -> Result<VendorActor, ApiError> {
    let user_id = ctx.user_id().ok_or(ApiError::Unauthorized)?;

    let row = match selected {
        Some(vendor_id) => sqlx::query!(
            r#"
            SELECT vm.vendor_id, p.role
            FROM app.vendor_members vm
            JOIN app.profiles p ON p.id = vm.user_id
            WHERE vm.user_id = $1 AND vm.vendor_id = $2 AND p.status = 'active'
            "#,
            user_id,
            vendor_id
        )
        .fetch_optional(&mut **tx)
        .await?,
        None => sqlx::query!(
            r#"
            SELECT vm.vendor_id, p.role
            FROM app.vendor_members vm
            JOIN app.profiles p ON p.id = vm.user_id
            WHERE vm.user_id = $1 AND p.status = 'active'
            ORDER BY vm.created_at
            LIMIT 1
            "#,
            user_id
        )
        .fetch_optional(&mut **tx)
        .await?,
    }
    .ok_or(ApiError::Forbidden)?;

    let ctx = RequestContext {
        request_id: ctx.request_id,
        actor: Actor::User {
            user_id,
            role: Some(row.role),
            vendor_id: Some(row.vendor_id),
            specialist_id: None,
        },
    };

    set_request_context(tx, &ctx).await?;

    Ok(VendorActor {
        ctx,
        vendor_id: row.vendor_id,
    })
}

pub async fn resolve_specialist_actor(
    tx: &mut Transaction<'_, Postgres>,
    ctx: &RequestContext,
) -> Result<SpecialistActor, ApiError> {
    let user_id = ctx.user_id().ok_or(ApiError::Unauthorized)?;

    let row = sqlx::query!(
        r#"
        SELECT s.id AS specialist_id, p.role
        FROM app.specialists s
        JOIN app.profiles p ON p.id = s.user_id
        WHERE s.user_id = $1 AND s.deleted_at IS NULL AND p.status = 'active'
        "#,
        user_id
    )
    .fetch_optional(&mut **tx)
    .await?
    .ok_or(ApiError::Forbidden)?;

    let ctx = RequestContext {
        request_id: ctx.request_id,
        actor: Actor::User {
            user_id,
            role: Some(row.role),
            vendor_id: None,
            specialist_id: Some(row.specialist_id),
        },
    };

    set_request_context(tx, &ctx).await?;

    Ok(SpecialistActor {
        ctx,
        specialist_id: row.specialist_id,
    })
}

pub async fn resolve_admin_actor(
    tx: &mut Transaction<'_, Postgres>,
    ctx: &RequestContext,
) -> Result<AdminActor, ApiError> {
    let user_id = ctx.user_id().ok_or(ApiError::Unauthorized)?;

    let row = sqlx::query!(
        r#"
        SELECT role FROM app.profiles
        WHERE id = $1 AND status = 'active'
          AND role IN ('ops_admin','finance_admin','super_admin')
        "#,
        user_id
    )
    .fetch_optional(&mut **tx)
    .await?
    .ok_or(ApiError::Forbidden)?;

    let ctx = RequestContext {
        request_id: ctx.request_id,
        actor: Actor::User {
            user_id,
            role: Some(row.role.clone()),
            vendor_id: None,
            specialist_id: None,
        },
    };

    set_request_context(tx, &ctx).await?;

    Ok(AdminActor {
        ctx,
        role: row.role,
    })
}
