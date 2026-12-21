use sqlx::{Postgres, Transaction};
use uuid::Uuid;

use crate::{
    admin::dto::*, consultations::dto::MessageDto, crypto::ContentCipher, error::ApiError,
    http::extract::AdminActor,
};

pub async fn moderate_vendor(
    tx: &mut Transaction<'_, Postgres>,
    actor: &AdminActor,
    vendor_id: Uuid,
    payload: ModerationRequest,
) -> Result<(), ApiError> {
    let status = match payload.decision.as_str() {
        "approve" => "approved",
        "reject" => "rejected",
        "suspend" => "suspended",
        _ => {
            return Err(ApiError::Validation(
                "decision must be approve, reject or suspend".to_string(),
            ))
        }
    };

    let before = sqlx::query!(
        r#"SELECT status::text AS "status!" FROM app.vendors WHERE id = $1 FOR UPDATE"#,
        vendor_id
    )
    .fetch_optional(&mut **tx)
    .await?
    .ok_or(ApiError::NotFound)?;

    sqlx::query!(
        r#"
        UPDATE app.vendors
           SET status = $2, reviewed_by = $3, reviewed_at = now(),
               review_note = $4
         WHERE id = $1
        "#,
        vendor_id,
        status,
        actor.ctx.user_id(),
        payload.note
    )
    .execute(&mut **tx)
    .await?;

    audit_decision(
        tx,
        "vendor.moderated",
        "vendor",
        vendor_id,
        &before.status,
        status,
        &payload.note,
    )
    .await
}

pub async fn moderate_service_provider(
    tx: &mut Transaction<'_, Postgres>,
    _actor: &AdminActor,
    provider_id: Uuid,
    payload: ModerationRequest,
) -> Result<(), ApiError> {
    let status = match payload.decision.as_str() {
        "approve" => "approved",
        "reject" => "rejected",
        "suspend" => "suspended",
        _ => {
            return Err(ApiError::Validation(
                "decision must be approve, reject or suspend".into(),
            ))
        }
    };
    let before = sqlx::query!(
        r#"SELECT status::text AS "status!" FROM app.service_providers
           WHERE id = $1 AND deleted_at IS NULL
             AND NOT EXISTS (
               SELECT 1 FROM app.specialists s WHERE s.provider_id = app.service_providers.id
             )
           FOR UPDATE"#,
        provider_id
    )
    .fetch_optional(&mut **tx)
    .await?
    .ok_or(ApiError::NotFound)?;
    sqlx::query!(
        r#"UPDATE app.service_providers
              SET status = $2::text::app.service_provider_status
            WHERE id = $1"#,
        provider_id,
        status
    )
    .execute(&mut **tx)
    .await?;
    audit_decision(
        tx,
        "service_provider.moderated",
        "service_provider",
        provider_id,
        &before.status,
        status,
        &payload.note,
    )
    .await
}

pub async fn moderate_specialist(
    tx: &mut Transaction<'_, Postgres>,
    actor: &AdminActor,
    specialist_id: Uuid,
    payload: ModerationRequest,
) -> Result<(), ApiError> {
    let status = match payload.decision.as_str() {
        "approve" => "approved",
        "reject" => "rejected",
        "suspend" => "suspended",
        _ => {
            return Err(ApiError::Validation(
                "decision must be approve, reject or suspend".to_string(),
            ))
        }
    };

    let before = sqlx::query!(
        r#"SELECT status::text AS "status!" FROM app.specialists WHERE id = $1 FOR UPDATE"#,
        specialist_id
    )
    .fetch_optional(&mut **tx)
    .await?
    .ok_or(ApiError::NotFound)?;

    sqlx::query!(
        r#"
        UPDATE app.specialists
           SET status = $2::text::app.specialist_status,
               verified_by = $3,
               verified_at = CASE WHEN $2 = 'approved' THEN now() ELSE verified_at END,
               review_note = $4
         WHERE id = $1
        "#,
        specialist_id,
        status,
        actor.ctx.user_id(),
        payload.note
    )
    .execute(&mut **tx)
    .await?;

    audit_decision(
        tx,
        "specialist.moderated",
        "specialist",
        specialist_id,
        &before.status,
        status,
        &payload.note,
    )
    .await
}

pub async fn moderate_product(
    tx: &mut Transaction<'_, Postgres>,
    product_id: Uuid,
    payload: ModerationRequest,
) -> Result<(), ApiError> {
    let status = match payload.decision.as_str() {
        "approve" => "active",
        "reject" => "rejected",
        "archive" => "archived",
        _ => {
            return Err(ApiError::Validation(
                "decision must be approve, reject or archive".to_string(),
            ))
        }
    };

    let before = sqlx::query!(
        r#"SELECT status::text AS "status!", vendor_id AS "vendor_id!" FROM app.products WHERE id = $1 FOR UPDATE"#,
        product_id
    )
    .fetch_optional(&mut **tx)
    .await?
    .ok_or(ApiError::NotFound)?;

    sqlx::query!(
        r#"
        UPDATE app.products
           SET status = $2, review_note = $3
         WHERE id = $1
        "#,
        product_id,
        status,
        payload.note
    )
    .execute(&mut **tx)
    .await?;

    audit_decision(
        tx,
        "product.moderated",
        "product",
        product_id,
        &before.status,
        status,
        &payload.note,
    )
    .await?;

    sqlx::query("SELECT app.enqueue_product_moderated($1, $2, $3)")
        .bind(product_id)
        .bind(before.vendor_id)
        .bind(status)
        .execute(&mut **tx)
        .await?;

    Ok(())
}

pub async fn read_sensitive_messages(
    tx: &mut Transaction<'_, Postgres>,
    cipher: &ContentCipher,
    booking_id: Uuid,
    reason: String,
) -> Result<Vec<MessageDto>, ApiError> {
    let rows = sqlx::query!(
        r#"
        SELECT id AS "id!", sender_role AS "sender_role!", body_cipher AS "body_cipher!", cipher_key_version AS "cipher_key_version!",
               attachment_key, created_at AS "created_at!", read_at
        FROM app.admin_read_consult_messages($1,$2)
        "#,
        booking_id,
        reason
    )
    .fetch_all(&mut **tx)
    .await?;

    rows.into_iter()
        .map(|row| {
            Ok(MessageDto {
                id: row.id,
                sender_role: row.sender_role,
                body: cipher.decrypt(&row.body_cipher, row.cipher_key_version)?,
                attachment_key: row.attachment_key,
                created_at: row.created_at,
                read_at: row.read_at,
            })
        })
        .collect()
}

pub async fn decide_payout_destination(
    tx: &mut Transaction<'_, Postgres>,
    actor: &AdminActor,
    change_id: i64,
    payload: PayoutDecisionRequest,
) -> Result<(), ApiError> {
    let status = match payload.decision.as_str() {
        "approve" => "approved",
        "reject" => "rejected",
        _ => {
            return Err(ApiError::Validation(
                "decision must be approve or reject".to_string(),
            ))
        }
    };

    let change = sqlx::query!(
        r#"
        SELECT vendor_id, specialist_id, new_phone_e164, new_network
        FROM app.payout_destination_changes
        WHERE id = $1 AND status = 'pending'
        FOR UPDATE
        "#,
        change_id
    )
    .fetch_optional(&mut **tx)
    .await?
    .ok_or(ApiError::NotFound)?;

    if status == "approved" {
        if let Some(vendor_id) = change.vendor_id {
            sqlx::query!(
                r#"
                UPDATE app.vendors
                   SET payout_phone_e164 = $2, payout_network = $3
                 WHERE id = $1
                "#,
                vendor_id,
                change.new_phone_e164,
                change.new_network
            )
            .execute(&mut **tx)
            .await?;
        } else if let Some(specialist_id) = change.specialist_id {
            sqlx::query!(
                r#"
                UPDATE app.specialists
                   SET payout_phone_e164 = $2, payout_network = $3
                 WHERE id = $1
                "#,
                specialist_id,
                change.new_phone_e164,
                change.new_network
            )
            .execute(&mut **tx)
            .await?;
        }
    }

    sqlx::query!(
        r#"
        UPDATE app.payout_destination_changes
           SET status = $2, approved_by = $3, decided_at = now()
         WHERE id = $1
        "#,
        change_id,
        status,
        actor.ctx.user_id()
    )
    .execute(&mut **tx)
    .await?;

    sqlx::query("SELECT app.record_payout_destination_decision($1, $2)")
        .bind(change_id)
        .bind(status)
        .execute(&mut **tx)
        .await?;

    Ok(())
}

async fn audit_decision(
    tx: &mut Transaction<'_, Postgres>,
    action: &str,
    entity_type: &str,
    entity_id: Uuid,
    before: &str,
    after: &str,
    reason: &str,
) -> Result<(), ApiError> {
    sqlx::query("SELECT app.record_admin_decision($1, $2, $3, $4, $5, $6)")
        .bind(action)
        .bind(entity_type)
        .bind(entity_id)
        .bind(reason)
        .bind(before)
        .bind(after)
        .execute(&mut **tx)
        .await?;
    Ok(())
}
