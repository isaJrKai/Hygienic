use chrono::Duration;
use sqlx::{Postgres, Transaction};
use uuid::Uuid;

use crate::{
    auth::context::RequestContext, consultations::dto::*, crypto::ContentCipher, error::ApiError,
    ids, phone,
};

pub async fn search_specialists(
    pool: &sqlx::PgPool,
    query: SpecialistSearch,
) -> Result<Vec<PublicSpecialistDto>, ApiError> {
    let limit = query.limit.clamp(1, 50);
    let offset = query.offset.max(0);

    let rows = sqlx::query!(
        r#"
        SELECT s.id AS "id!", s.slug::text AS "slug!", s.display_name AS "display_name!",
               s.specialist_type::text AS "specialist_type!", s.scope_flag::text AS "scope_flag!",
               s.headline, s.languages AS "languages!",
               COALESCE(AVG(r.rating) FILTER (WHERE r.status = 'published'), 0)::float8 AS "average_rating!"
        FROM app.specialists s
        LEFT JOIN app.consult_reviews r ON r.specialist_id = s.id
        WHERE s.status = 'approved'
          AND s.deleted_at IS NULL
          AND (
            s.scope_flag <> 'clinical'
            OR (
              NULLIF(btrim(s.register_name), '') IS NOT NULL
              AND NULLIF(btrim(s.register_number), '') IS NOT NULL
              AND (s.register_expires_on IS NULL OR s.register_expires_on >= CURRENT_DATE)
              AND s.verified_by IS NOT NULL
              AND s.verified_at IS NOT NULL
              AND EXISTS (
                SELECT 1
                FROM app.specialist_categories sc
                JOIN app.categories cat ON cat.id = sc.category_id
                WHERE sc.specialist_id = s.id
                  AND sc.approved_by IS NOT NULL
                  AND cat.is_active
                  AND cat.allows_consultation
              )
            )
          )
          AND ($1::text IS NULL OR s.specialist_type = $1)
          AND ($2::text IS NULL OR $2::app.consult_mode = ANY(s.consult_modes))
        GROUP BY s.id
        ORDER BY COALESCE(AVG(r.rating) FILTER (WHERE r.status = 'published'), 0) DESC, s.display_name
        LIMIT $3 OFFSET $4
        "#,
        query.specialist_type,
        query.mode,
        limit,
        offset
    )
    .fetch_all(pool)
    .await?;

    Ok(rows
        .into_iter()
        .map(|row| PublicSpecialistDto {
            id: row.id,
            slug: row.slug,
            display_name: row.display_name,
            specialist_type: row.specialist_type,
            scope_flag: row.scope_flag,
            headline: row.headline,
            languages: row.languages,
            average_rating: row.average_rating,
        })
        .collect())
}

pub async fn list_specialist_categories(
    pool: &sqlx::PgPool,
    specialist_id: Uuid,
) -> Result<Vec<SpecialistCategoryDto>, ApiError> {
    let rows = sqlx::query_as::<_, SpecialistCategoryDto>(
        r#"
        SELECT c.id, c.slug::text AS slug, c.name,
               c.sensitivity::text AS sensitivity, c.age_scope::text AS age_scope
        FROM app.specialist_categories sc
        JOIN app.categories c ON c.id = sc.category_id
        JOIN app.specialists s ON s.id = sc.specialist_id
        WHERE sc.specialist_id = $1
          AND sc.approved_by IS NOT NULL
          AND c.is_active
          AND c.allows_consultation
          AND s.status = 'approved'
          AND s.deleted_at IS NULL
          AND (
            s.scope_flag <> 'clinical'
            OR (
              NULLIF(btrim(s.register_name), '') IS NOT NULL
              AND NULLIF(btrim(s.register_number), '') IS NOT NULL
              AND (s.register_expires_on IS NULL OR s.register_expires_on >= CURRENT_DATE)
              AND s.verified_by IS NOT NULL
              AND s.verified_at IS NOT NULL
            )
          )
        ORDER BY c.name
        "#,
    )
    .bind(specialist_id)
    .fetch_all(pool)
    .await?;

    Ok(rows)
}

pub async fn slots(
    pool: &sqlx::PgPool,
    specialist_id: Uuid,
    query: SlotQuery,
) -> Result<Vec<SlotDto>, ApiError> {
    if query.to < query.from || query.to - query.from > chrono::Duration::days(30) {
        return Err(ApiError::Validation(
            "slot range must be between 1 and 30 days".to_string(),
        ));
    }

    let rows = sqlx::query_as!(
        SlotDto,
        r#"
        SELECT slot_start AS "slot_start!", slot_end AS "slot_end!"
        FROM app.available_slots($1,$2,$3,$4,$5)
        "#,
        specialist_id,
        query.service_id,
        query.from,
        query.to,
        query.category_id
    )
    .fetch_all(pool)
    .await?;

    Ok(rows)
}

pub async fn create_booking(
    tx: &mut Transaction<'_, Postgres>,
    cipher: &ContentCipher,
    ctx: &RequestContext,
    payload: CreateBookingRequest,
) -> Result<BookingCreatedDto, ApiError> {
    let user_id = ctx.user_id().ok_or(ApiError::Unauthorized)?;

    let service = sqlx::query!(
        r#"
        SELECT cs.id, cs.mode::text AS mode, cs.duration_min, cs.price_ugx,
               cs.is_free, s.commission_bps, s.status::text AS specialist_status,
               NULLIF(s.scope_flag, '') AS specialist_scope, s.register_name, s.register_number,
               s.licence_doc_key, s.register_expires_on, s.verified_by, s.verified_at
        FROM app.consult_services cs
        JOIN app.specialists s ON s.id = cs.specialist_id
        WHERE cs.id = $1 AND cs.specialist_id = $2 AND cs.is_active
        "#,
        payload.service_id,
        payload.specialist_id
    )
    .fetch_optional(&mut **tx)
    .await?
    .ok_or(ApiError::NotFound)?;

    if service.specialist_status.as_deref() != Some("approved") {
        return Err(ApiError::Conflict(
            "this specialist is not accepting bookings".to_string(),
        ));
    }

    let is_clinical = service.specialist_scope.as_deref() == Some("clinical");
    let registration_current = service
        .register_expires_on
        .map_or(true, |expires| expires >= chrono::Utc::now().date_naive());
    let clinical_evidence_present = service
        .register_name
        .as_deref()
        .is_some_and(|value| !value.trim().is_empty())
        && service
            .register_number
            .as_deref()
            .is_some_and(|value| !value.trim().is_empty())
        && service.verified_by.is_some()
        && service.verified_at.is_some();

    if is_clinical && (!registration_current || !clinical_evidence_present) {
        return Err(ApiError::Conflict(
            "this clinical specialist's registration evidence is missing or out of date"
                .to_string(),
        ));
    }
    if is_clinical && payload.category_id.is_none() {
        return Err(ApiError::Validation(
            "select the care category for this clinical booking".to_string(),
        ));
    }

    let slot_end = payload.scheduled_start + Duration::minutes(i64::from(service.duration_min));

    let slot_exists = sqlx::query!(
        r#"
        SELECT 1 AS present
        FROM app.available_slots(
          $1, $2, $3::timestamptz::date, $3::timestamptz::date, $5
        )
        WHERE slot_start = $3 AND slot_end = $4
        LIMIT 1
        "#,
        payload.specialist_id,
        payload.service_id,
        payload.scheduled_start,
        slot_end,
        payload.category_id
    )
    .fetch_optional(&mut **tx)
    .await?;

    if slot_exists.is_none() {
        return Err(ApiError::Conflict(
            "that appointment time is no longer available".to_string(),
        ));
    }

    let category = match payload.category_id {
        Some(category_id) => {
            sqlx::query!(
                r#"
                SELECT sensitivity::text AS sensitivity, age_scope::text AS age_scope
                FROM app.categories
                WHERE id = $1 AND allows_consultation AND is_active
                "#,
                category_id
            )
            .fetch_optional(&mut **tx)
            .await?
        }
        None => None,
    };

    if payload.category_id.is_some() && category.is_none() {
        return Err(ApiError::Validation(
            "that care category is not available for consultation".to_string(),
        ));
    }

    if category
        .as_ref()
        .is_some_and(|row| row.age_scope.as_deref() == Some("adult_only") && !payload.age_confirmed)
    {
        return Err(ApiError::Validation(
            "confirm that the client is at least 18 for this consultation".to_string(),
        ));
    }

    if is_clinical {
        let category_id = payload.category_id.ok_or_else(|| {
            ApiError::Validation("select the care category for this clinical booking".to_string())
        })?;
        let category_approved = sqlx::query_scalar::<_, bool>(
            r#"
            SELECT EXISTS (
              SELECT 1
              FROM app.specialist_categories sc
              WHERE sc.specialist_id = $1
                AND sc.category_id = $2
                AND sc.approved_by IS NOT NULL
            )
            "#,
        )
        .bind(payload.specialist_id)
        .bind(category_id)
        .fetch_one(&mut **tx)
        .await?;

        if !category_approved {
            return Err(ApiError::Conflict(
                "this specialist is not approved for the selected care category".to_string(),
            ));
        }
    }

    let sensitivity = category
        .as_ref()
        .map(|row| row.sensitivity.as_deref().unwrap_or("standard"))
        .unwrap_or("standard");

    let payment_method = if service.is_free {
        "free".to_string()
    } else {
        match payload.payment_method.as_str() {
            "mtn_momo" | "airtel_money" => payload.payment_method.clone(),
            _ => {
                return Err(ApiError::Validation(
                    "paid consultations require MTN MoMo or Airtel Money".to_string(),
                ))
            }
        }
    };

    let commission = (service.price_ugx * i64::from(service.commission_bps)) / 10_000;
    let specialist_net = service.price_ugx - commission;
    let status = if service.is_free {
        "confirmed"
    } else {
        "pending_payment"
    };

    let (reason_cipher, key_version) = cipher.encrypt(&payload.reason)?;
    let booking_id = Uuid::new_v4();
    let mut booking_number = ids::public_booking_number();

    loop {
        let result = sqlx::query!(
            r#"
            INSERT INTO app.bookings (
              id, booking_number, client_user_id, specialist_id, service_id,
              mode, status, category_id, sensitivity, scheduled_start,
              scheduled_end, price_ugx, commission_ugx, specialist_net_ugx,
              payment_method, client_reason_cipher, cipher_key_version,
              age_confirmed, guardian_user_id, confirmed_at
            )
            VALUES (
              $1,$2,$3,$4,$5,$6::text::app.consult_mode,$7::text::app.booking_status,
              $8,$9::text::app.sensitivity,$10,$11,$12,$13,$14,$15,$16,$17,$18,$19,
              CASE WHEN $7 = 'confirmed' THEN now() ELSE NULL END
            )
            "#,
            booking_id,
            booking_number,
            user_id,
            payload.specialist_id,
            payload.service_id,
            service.mode,
            status,
            payload.category_id,
            sensitivity,
            payload.scheduled_start,
            slot_end,
            service.price_ugx,
            commission,
            specialist_net,
            payment_method,
            reason_cipher,
            key_version,
            payload.age_confirmed,
            payload.guardian_user_id
        )
        .execute(&mut **tx)
        .await;

        match result {
            Ok(_) => break,
            Err(sqlx::Error::Database(database))
                if database.constraint() == Some("bookings_booking_number_key") =>
            {
                booking_number = ids::public_booking_number();
            }
            Err(sqlx::Error::Database(database))
                if database.constraint() == Some("bookings_no_overlap") =>
            {
                return Err(ApiError::Conflict(
                    "that appointment time was just booked".to_string(),
                ))
            }
            Err(error) => return Err(ApiError::Database(error)),
        }
    }

    let (provider, our_ref, payer) = if service.is_free {
        (None, None, None)
    } else {
        let payer = payload
            .payer_phone
            .as_deref()
            .ok_or_else(|| ApiError::Validation("payer phone is required".to_string()))
            .and_then(phone::normalise_ug)?;
        let provider = if payment_method == "mtn_momo" {
            "mtn_momo".to_string()
        } else {
            "airtel_money".to_string()
        };
        (Some(provider), Some(ids::payment_ref()), Some(payer))
    };

    let payment_id =
        sqlx::query_scalar::<_, Option<Uuid>>("SELECT app.record_consult_booking($1, $2, $3, $4)")
            .bind(booking_id)
            .bind(provider.as_deref())
            .bind(our_ref.as_deref())
            .bind(payer.as_deref())
            .fetch_one(&mut **tx)
            .await?;

    Ok(BookingCreatedDto {
        booking_id,
        booking_number,
        status: status.to_string(),
        scheduled_start: payload.scheduled_start,
        scheduled_end: slot_end,
        price_ugx: service.price_ugx,
        payment_id,
    })
}

pub async fn list_bookings(
    tx: &mut Transaction<'_, Postgres>,
) -> Result<Vec<BookingDto>, ApiError> {
    let rows = sqlx::query_as!(
        BookingDto,
        r#"
        SELECT b.id AS "id!", COALESCE(b.booking_number::text, '') AS "booking_number!", b.specialist_id AS "specialist_id!",
               COALESCE(s.display_name, '') AS "specialist_name!", COALESCE(cs.title, '') AS "service_title!",
               COALESCE(b.mode::text, '') AS "mode!", b.status::text AS "status!",
               b.scheduled_start, b.scheduled_end, b.price_ugx AS "price_ugx!", b.version AS "version!"
        FROM app.bookings b
        JOIN app.specialists s ON s.id = b.specialist_id
        JOIN app.consult_services cs ON cs.id = b.service_id
        ORDER BY b.created_at DESC
        LIMIT 100
        "#
    )
    .fetch_all(&mut **tx)
    .await?;

    Ok(rows)
}

pub async fn send_message(
    tx: &mut Transaction<'_, Postgres>,
    cipher: &ContentCipher,
    ctx: &RequestContext,
    booking_id: Uuid,
    payload: SendMessageRequest,
) -> Result<MessageDto, ApiError> {
    let user_id = ctx.user_id().ok_or(ApiError::Unauthorized)?;

    let booking = sqlx::query!(
        r#"
        SELECT client_user_id AS "client_user_id!", specialist_id AS "specialist_id!", status::text AS "status!"
        FROM app.bookings
        WHERE id = $1
        "#,
        booking_id
    )
    .fetch_optional(&mut **tx)
    .await?
    .ok_or(ApiError::NotFound)?;

    if !matches!(booking.status.as_str(), "confirmed" | "in_progress") {
        return Err(ApiError::Conflict(
            "messages are available only during a confirmed consultation".to_string(),
        ));
    }

    let specialist_user = sqlx::query!(
        "SELECT user_id FROM app.specialists WHERE id = $1",
        booking.specialist_id
    )
    .fetch_one(&mut **tx)
    .await?
    .user_id;

    let sender_role = if user_id == booking.client_user_id {
        "client"
    } else if user_id == specialist_user {
        "specialist"
    } else {
        return Err(ApiError::Forbidden);
    };

    if let Some(key) = &payload.attachment_key {
        let expected = format!("bookings/{booking_id}/");
        if !key.starts_with(&expected) {
            return Err(ApiError::Forbidden);
        }
    }

    let (body_cipher, key_version) = cipher.encrypt(&payload.body)?;

    let row = sqlx::query!(
        r#"
        INSERT INTO app.consult_messages (
          booking_id, sender_user_id, sender_role,
          body_cipher, cipher_key_version, attachment_key
        )
        VALUES ($1,$2,$3,$4,$5,$6)
        RETURNING id AS "id!", sender_role AS "sender_role!", attachment_key, created_at AS "created_at!", read_at
        "#,
        booking_id,
        user_id,
        sender_role,
        body_cipher,
        key_version,
        payload.attachment_key
    )
    .fetch_one(&mut **tx)
    .await?;

    sqlx::query("SELECT app.record_consult_message_created($1, $2)")
        .bind(booking_id)
        .bind(row.id)
        .execute(&mut **tx)
        .await?;

    Ok(MessageDto {
        id: row.id,
        sender_role: row.sender_role,
        body: payload.body,
        attachment_key: row.attachment_key,
        created_at: row.created_at,
        read_at: row.read_at,
    })
}

pub async fn list_messages(
    tx: &mut Transaction<'_, Postgres>,
    cipher: &ContentCipher,
    booking_id: Uuid,
) -> Result<Vec<MessageDto>, ApiError> {
    let rows = sqlx::query!(
        r#"
        SELECT id AS "id!", sender_role AS "sender_role!", body_cipher AS "body_cipher!", cipher_key_version AS "cipher_key_version!",
               attachment_key, created_at AS "created_at!", read_at
        FROM app.consult_messages
        WHERE booking_id = $1
        ORDER BY created_at, id
        LIMIT 500
        "#,
        booking_id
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

pub async fn change_status(
    tx: &mut Transaction<'_, Postgres>,
    cipher: &ContentCipher,
    _ctx: &RequestContext,
    booking_id: Uuid,
    payload: BookingStatusRequest,
) -> Result<(), ApiError> {
    let before = sqlx::query!(
        "SELECT status::text AS status, version FROM app.bookings WHERE id = $1 FOR UPDATE",
        booking_id
    )
    .fetch_optional(&mut **tx)
    .await?
    .ok_or(ApiError::NotFound)?;

    if before.version != payload.expected_version {
        return Err(ApiError::Conflict(
            "this booking changed. Refresh and try again.".to_string(),
        ));
    }

    let (cancel_reason_cipher, cancel_reason_key_version) =
        if let Some(reason) = payload.reason.as_deref() {
            let (encrypted, version) = cipher.encrypt(reason)?;
            (Some(encrypted), Some(version))
        } else {
            (None, None)
        };

    let changed = sqlx::query!(
        r#"
        UPDATE app.bookings
           SET status = $2::text::app.booking_status,
               cancel_reason_cipher = COALESCE($3, cancel_reason_cipher),
               cancel_reason_cipher_key_version =
                 COALESCE($4, cancel_reason_cipher_key_version)
         WHERE id = $1 AND version = $5
        "#,
        booking_id,
        payload.status,
        cancel_reason_cipher,
        cancel_reason_key_version,
        payload.expected_version
    )
    .execute(&mut **tx)
    .await
    .map_err(|error| match &error {
        sqlx::Error::Database(database) => match database.code().as_deref() {
            Some("23514") => {
                ApiError::Validation("that booking status change is not allowed".to_string())
            }
            Some("42501") => ApiError::Forbidden,
            _ => ApiError::Database(error),
        },
        _ => ApiError::Database(error),
    })?
    .rows_affected();

    if changed != 1 {
        return Err(ApiError::Conflict(
            "booking was modified concurrently".to_string(),
        ));
    }

    sqlx::query("SELECT app.record_booking_status_changed($1, $2, $3)")
        .bind(booking_id)
        .bind(&before.status)
        .bind(&payload.status)
        .execute(&mut **tx)
        .await?;

    Ok(())
}

pub async fn review(
    tx: &mut Transaction<'_, Postgres>,
    ctx: &RequestContext,
    booking_id: Uuid,
    payload: ConsultReviewRequest,
) -> Result<Uuid, ApiError> {
    let user_id = ctx.user_id().ok_or(ApiError::Unauthorized)?;

    let booking = sqlx::query!(
        r#"
        SELECT specialist_id
        FROM app.bookings
        WHERE id = $1 AND client_user_id = $2 AND status = 'completed'
        "#,
        booking_id,
        user_id
    )
    .fetch_optional(&mut **tx)
    .await?
    .ok_or(ApiError::Forbidden)?;

    let row = sqlx::query!(
        r#"
        INSERT INTO app.consult_reviews (
          booking_id, specialist_id, client_user_id, rating, body
        )
        VALUES ($1,$2,$3,$4,$5)
        RETURNING id
        "#,
        booking_id,
        booking.specialist_id,
        user_id,
        payload.rating,
        payload.body
    )
    .fetch_one(&mut **tx)
    .await
    .map_err(|error| match &error {
        sqlx::Error::Database(database)
            if database.constraint() == Some("consult_reviews_booking_id_key") =>
        {
            ApiError::Conflict("this consultation has already been reviewed".to_string())
        }
        _ => ApiError::Database(error),
    })?;

    Ok(row.id)
}

pub async fn list_public_services(
    pool: &sqlx::PgPool,
    specialist_id: Uuid,
) -> Result<Vec<PublicServiceDto>, ApiError> {
    let rows = sqlx::query_as::<_, PublicServiceDto>(
        r#"
        SELECT cs.id, cs.title, cs.mode::text AS mode, cs.duration_min,
               cs.price_ugx, cs.is_free, cs.description
        FROM app.consult_services cs
        JOIN app.specialists s ON s.id = cs.specialist_id
        WHERE cs.specialist_id = $1
          AND cs.is_active
          AND s.status = 'approved'
          AND s.deleted_at IS NULL
          AND (
            s.scope_flag <> 'clinical'
            OR (
              NULLIF(btrim(s.register_name), '') IS NOT NULL
              AND NULLIF(btrim(s.register_number), '') IS NOT NULL
              AND (s.register_expires_on IS NULL OR s.register_expires_on >= CURRENT_DATE)
              AND s.verified_by IS NOT NULL
              AND s.verified_at IS NOT NULL
              AND EXISTS (
                SELECT 1
                FROM app.specialist_categories sc
                JOIN app.categories cat ON cat.id = sc.category_id
                WHERE sc.specialist_id = s.id
                  AND sc.approved_by IS NOT NULL
                  AND cat.is_active
                  AND cat.allows_consultation
              )
            )
          )
        ORDER BY cs.price_ugx, cs.duration_min, cs.title
        "#,
    )
    .bind(specialist_id)
    .fetch_all(pool)
    .await?;
    Ok(rows)
}
