use chrono::Duration;
use sqlx::{Postgres, Transaction};
use uuid::Uuid;

use crate::{
    auth::context::RequestContext,
    consultations::dto::*,
    crypto::ContentCipher,
    error::ApiError,
    ids,
    phone,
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
        FROM app.available_slots($1,$2,$3,$4)
        "#,
        specialist_id,
        query.service_id,
        query.from,
        query.to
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
               cs.is_free, s.commission_bps, s.status::text AS specialist_status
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

    let slot_end = payload.scheduled_start + Duration::minutes(i64::from(service.duration_min));

    let slot_exists = sqlx::query!(
        r#"
        SELECT 1 AS present
        FROM app.available_slots(
          $1, $2, $3::timestamptz::date, $3::timestamptz::date
        )
        WHERE slot_start = $3 AND slot_end = $4
        LIMIT 1
        "#,
        payload.specialist_id,
        payload.service_id,
        payload.scheduled_start,
        slot_end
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

    if category
        .as_ref()
        .is_some_and(|row| row.age_scope.as_deref() == Some("adult_only") && !payload.age_confirmed)
    {
        return Err(ApiError::Validation(
            "confirm that the client is at least 18 for this consultation".to_string(),
        ));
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

    let commission =
        (service.price_ugx * i64::from(service.commission_bps)) / 10_000;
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

    let payment_id = if service.is_free {
        None
    } else {
        let payer = payload
            .payer_phone
            .as_deref()
            .ok_or_else(|| ApiError::Validation("payer phone is required".to_string()))
            .and_then(phone::normalise_ug)?;

        let id = Uuid::new_v4();
        let provider = if payment_method == "mtn_momo" {
            "mtn_momo"
        } else {
            "airtel_money"
        };

        sqlx::query!(
            r#"
            INSERT INTO app.payments (
              id, booking_id, provider, our_ref,
              payer_phone_e164, amount_ugx, status
            )
            VALUES ($1,$2,$3,$4,$5,$6,'initiated')
            "#,
            id,
            booking_id,
            provider,
            ids::payment_ref(),
            payer,
            service.price_ugx
        )
        .execute(&mut **tx)
        .await?;

        sqlx::query!(
            r#"
            INSERT INTO app.outbox (topic, aggregate_id, payload)
            VALUES (
              'payment.initiate', $1,
              jsonb_build_object(
                'payment_id', $1::uuid, 'booking_id', $2::uuid, 'provider', $3::text
              )
            )
            "#,
            id,
            booking_id,
            provider
        )
        .execute(&mut **tx)
        .await?;

        Some(id)
    };

    sqlx::query!(
        r#"
        INSERT INTO app.audit_log (
          actor_user_id, actor_role, specialist_id, action,
          entity_type, entity_id, after, request_id
        )
        VALUES (
          $1, app.current_role_name(), $2, 'booking.created',
          'booking', $3,
          jsonb_build_object('status', $4::text, 'price_ugx', $5::bigint),
          current_setting('app.request_id', true)
        )
        "#,
        user_id,
        payload.specialist_id,
        booking_id,
        status,
        service.price_ugx
    )
    .execute(&mut **tx)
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
        SELECT client_user_id AS "client_user_id!", specialist_id AS "specialist_id!", status::text AS status
        FROM app.bookings
        WHERE id = $1
        "#,
        booking_id
    )
    .fetch_optional(&mut **tx)
    .await?
    .ok_or(ApiError::NotFound)?;

    if !matches!(booking.status.as_deref(), Some("confirmed" | "in_progress")) {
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

    sqlx::query!(
        r#"
        INSERT INTO app.outbox (topic, aggregate_id, payload)
        VALUES (
          'consult.message_created', $1,
          jsonb_build_object('booking_id', $1::uuid, 'message_id', $2::uuid)
        )
        "#,
        booking_id,
        row.id
    )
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
    ctx: &RequestContext,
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

    let changed = sqlx::query!(
        r#"
        UPDATE app.bookings
           SET status = $2::text::app.booking_status,
               cancel_reason = COALESCE($3, cancel_reason)
         WHERE id = $1 AND version = $4
        "#,
        booking_id,
        payload.status,
        payload.reason,
        payload.expected_version
    )
    .execute(&mut **tx)
    .await
    .map_err(|error| match &error {
        sqlx::Error::Database(database) => match database.code().as_deref() {
            Some("23514") => ApiError::Validation(
                "that booking status change is not allowed".to_string(),
            ),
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

    sqlx::query!(
        r#"
        INSERT INTO app.audit_log (
          actor_user_id, actor_role, specialist_id, action,
          entity_type, entity_id, before, after, request_id
        )
        SELECT $1, app.current_role_name(), specialist_id,
               'booking.status_changed', 'booking', id,
               jsonb_build_object('status', $2::text),
               jsonb_build_object('status', $3::text),
               current_setting('app.request_id', true)
        FROM app.bookings WHERE id = $4
        "#,
        ctx.user_id(),
        before.status,
        payload.status,
        booking_id
    )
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
