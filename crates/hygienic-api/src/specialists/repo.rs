use sqlx::{Postgres, Transaction};
use uuid::Uuid;

#[derive(Debug)]
struct ServiceRow {
    id: Uuid,
    title: String,
    mode: String,
    duration_min: i32,
    price_ugx: i64,
    is_free: bool,
    description: Option<String>,
    is_active: bool,
}


use crate::{
    auth::context::RequestContext,
    crypto::ContentCipher,
    error::ApiError,
    specialists::dto::*,
};

pub async fn apply(
    tx: &mut Transaction<'_, Postgres>,
    ctx: &RequestContext,
    payload: ApplyAsSpecialistRequest,
) -> Result<SpecialistDto, ApiError> {
    let user_id = ctx.user_id().ok_or(ApiError::Unauthorized)?;
    let slug = payload.slug.to_lowercase();

    let scope_flag = match payload.specialist_type.as_str() {
        "dentist" | "dental_hygienist" | "gynaecologist" | "midwife" | "nurse"
        | "dermatologist" | "optometrist" | "audiologist" | "ent_nurse"
        | "pharmacist" | "nutritionist" | "physiotherapist"
        | "occupational_therapist" => "clinical",
        "trichologist" | "continence_advisor" => "clinical_adjacent",
        "menstrual_health_educator" | "sexual_health_educator" => "educator",
        "wellbeing_counsellor" => "counsellor",
        "hygiene_advisor" => "advisor",
        _ => {
            return Err(ApiError::Validation(
                "unsupported specialist type".to_string(),
            ))
        }
    };

    let modes: Vec<String> = payload
        .consult_modes
        .iter()
        .filter(|mode| matches!(mode.as_str(), "chat" | "voice" | "video" | "in_person"))
        .cloned()
        .collect();

    if modes.is_empty() {
        return Err(ApiError::Validation(
            "select at least one supported consultation mode".to_string(),
        ));
    }

    let row = sqlx::query!(
        r#"
        INSERT INTO app.specialists (
          user_id, slug, display_name, specialist_type, scope_flag,
          headline, bio, languages, consult_modes, register_name,
          register_number, register_expires_on, licence_doc_key,
          id_doc_key, indemnity_doc_key
        )
        VALUES (
          $1,$2::text,$3,$4,$5,$6,$7,$8,
          $9::text[]::app.consult_mode[],$10,$11,$12,$13,$14,$15
        )
        RETURNING id AS "id!", slug::text AS "slug!", display_name AS "display_name!", specialist_type::text AS "specialist_type!",
                  scope_flag::text AS "scope_flag!", status::text AS "status!", headline, bio,
                  languages AS "languages!", commission_bps AS "commission_bps!"
        "#,
        user_id,
        slug,
        payload.display_name,
        payload.specialist_type,
        scope_flag,
        payload.headline,
        payload.bio,
        &payload.languages,
        &modes,
        payload.register_name,
        payload.register_number,
        payload.register_expires_on,
        payload.licence_doc_key,
        payload.id_doc_key,
        payload.indemnity_doc_key
    )
    .fetch_one(&mut **tx)
    .await
    .map_err(|error| match &error {
        sqlx::Error::Database(database)
            if database.constraint() == Some("specialists_user_id_key") =>
        {
            ApiError::Conflict("this account already has a specialist application".to_string())
        }
        sqlx::Error::Database(database)
            if database.constraint() == Some("specialists_slug_key") =>
        {
            ApiError::Conflict("that specialist address is already taken".to_string())
        }
        _ => ApiError::Database(error),
    })?;

    sqlx::query!(
        r#"
        INSERT INTO app.audit_log (
          actor_user_id, actor_role, specialist_id, action,
          entity_type, entity_id, after, request_id
        )
        VALUES (
          $1, app.current_role_name(), $2, 'specialist.applied',
          'specialist', $2,
          jsonb_build_object('specialist_type', $3::text),
          current_setting('app.request_id', true)
        )
        "#,
        user_id,
        row.id,
        payload.specialist_type
    )
    .execute(&mut **tx)
    .await?;

    sqlx::query!(
        r#"
        INSERT INTO app.outbox (topic, aggregate_id, payload)
        VALUES (
          'specialist.applied', $1,
          jsonb_build_object('specialist_id', $1::uuid)
        )
        "#,
        row.id
    )
    .execute(&mut **tx)
    .await?;

    Ok(SpecialistDto {
        id: row.id,
        slug: row.slug,
        display_name: row.display_name,
        specialist_type: row.specialist_type,
        scope_flag: row.scope_flag,
        status: row.status,
        headline: row.headline,
        bio: row.bio,
        languages: row.languages,
        commission_bps: row.commission_bps,
    })
}

pub async fn update_profile(
    tx: &mut Transaction<'_, Postgres>,
    specialist_id: Uuid,
    payload: UpdateSpecialistRequest,
) -> Result<SpecialistDto, ApiError> {
    let modes = payload.consult_modes.map(|values| {
        values
            .into_iter()
            .filter(|mode| matches!(mode.as_str(), "chat" | "voice" | "video" | "in_person"))
            .collect::<Vec<_>>()
    });

    if modes.as_ref().is_some_and(Vec::is_empty) {
        return Err(ApiError::Validation(
            "select at least one supported consultation mode".to_string(),
        ));
    }

    let row = sqlx::query!(
        r#"
        UPDATE app.specialists
           SET display_name = COALESCE($2, display_name),
               headline = COALESCE($3, headline),
               bio = COALESCE($4, bio),
               languages = COALESCE($5, languages),
               consult_modes = COALESCE($6::text[]::app.consult_mode[], consult_modes),
               in_person_address = COALESCE($7, in_person_address),
               agent_visible = COALESCE($8, agent_visible)
         WHERE id = $1 AND deleted_at IS NULL
         RETURNING id AS "id!", slug::text AS "slug!", display_name AS "display_name!", specialist_type::text AS "specialist_type!",
                   scope_flag::text AS "scope_flag!", status::text AS "status!", headline, bio,
                   languages AS "languages!", commission_bps AS "commission_bps!"
        "#,
        specialist_id,
        payload.display_name,
        payload.headline,
        payload.bio,
        payload.languages.as_deref(),
        modes.as_deref(),
        payload.in_person_address,
        payload.agent_visible
    )
    .fetch_optional(&mut **tx)
    .await?
    .ok_or(ApiError::NotFound)?;

    Ok(SpecialistDto {
        id: row.id,
        slug: row.slug,
        display_name: row.display_name,
        specialist_type: row.specialist_type,
        scope_flag: row.scope_flag,
        status: row.status,
        headline: row.headline,
        bio: row.bio,
        languages: row.languages,
        commission_bps: row.commission_bps,
    })
}

pub async fn dashboard(
    tx: &mut Transaction<'_, Postgres>,
    specialist_id: Uuid,
) -> Result<SpecialistDashboardDto, ApiError> {
    let row = sqlx::query!(
        r#"
        SELECT specialist_id AS "specialist_id!", display_name AS "display_name!", status::text AS "status!",
               upcoming_bookings, active_consultations,
               completed_consultations, average_rating::float8 AS "average_rating!",
               payable_balance_ugx
        FROM app.specialist_dashboard
        WHERE specialist_id = $1
        "#,
        specialist_id
    )
    .fetch_optional(&mut **tx)
    .await?
    .ok_or(ApiError::NotFound)?;

    Ok(SpecialistDashboardDto {
        specialist_id: row.specialist_id,
        display_name: row.display_name,
        status: row.status,
        upcoming_bookings: row.upcoming_bookings.unwrap_or(0),
        active_consultations: row.active_consultations.unwrap_or(0),
        completed_consultations: row.completed_consultations.unwrap_or(0),
        average_rating: row.average_rating,
        payable_balance_ugx: row.payable_balance_ugx.unwrap_or(0),
    })
}

pub async fn upsert_service(
    tx: &mut Transaction<'_, Postgres>,
    specialist_id: Uuid,
    service_id: Option<Uuid>,
    payload: UpsertServiceRequest,
) -> Result<ServiceDto, ApiError> {
    if payload.is_free && payload.price_ugx != 0 {
        return Err(ApiError::Validation(
            "a free consultation must have a zero price".to_string(),
        ));
    }
    if !payload.is_free && payload.price_ugx < 1_000 {
        return Err(ApiError::Validation(
            "a paid consultation must cost at least UGX 1,000".to_string(),
        ));
    }
    if !matches!(payload.mode.as_str(), "chat" | "voice" | "video" | "in_person") {
        return Err(ApiError::Validation(
            "unsupported consultation mode".to_string(),
        ));
    }

    let row = match service_id {
        Some(id) => {
            sqlx::query_as!(ServiceRow,
                r#"
                UPDATE app.consult_services
                   SET title = $3,
                       mode = $4::text::app.consult_mode,
                       duration_min = $5,
                       price_ugx = $6,
                       is_free = $7,
                       description = $8,
                       is_active = $9
                 WHERE id = $2 AND specialist_id = $1
                 RETURNING id AS "id!", title AS "title!", mode::text AS "mode!", duration_min AS "duration_min!",
                           price_ugx AS "price_ugx!", is_free AS "is_free!", description, is_active AS "is_active!"
                "#,
                specialist_id,
                id,
                payload.title,
                payload.mode,
                payload.duration_min,
                payload.price_ugx,
                payload.is_free,
                payload.description,
                payload.is_active
            )
            .fetch_optional(&mut **tx)
            .await?
            .ok_or(ApiError::NotFound)?
        }
        None => {
            sqlx::query_as!(ServiceRow,
                r#"
                INSERT INTO app.consult_services (
                  specialist_id, title, mode, duration_min, price_ugx,
                  is_free, description, is_active
                )
                VALUES ($1,$2,$3::text::app.consult_mode,$4,$5,$6,$7,$8)
                RETURNING id AS "id!", title AS "title!", mode::text AS "mode!", duration_min AS "duration_min!",
                          price_ugx AS "price_ugx!", is_free AS "is_free!", description, is_active AS "is_active!"
                "#,
                specialist_id,
                payload.title,
                payload.mode,
                payload.duration_min,
                payload.price_ugx,
                payload.is_free,
                payload.description,
                payload.is_active
            )
            .fetch_one(&mut **tx)
            .await?
        }
    };

    Ok(ServiceDto {
        id: row.id,
        title: row.title,
        mode: row.mode,
        duration_min: row.duration_min,
        price_ugx: row.price_ugx,
        is_free: row.is_free,
        description: row.description,
        is_active: row.is_active,
    })
}

pub async fn replace_availability(
    tx: &mut Transaction<'_, Postgres>,
    specialist_id: Uuid,
    rules: Vec<AvailabilityRuleRequest>,
) -> Result<Vec<AvailabilityRuleDto>, ApiError> {
    for rule in &rules {
        if rule.end_minute <= rule.start_minute {
            return Err(ApiError::Validation(
                "availability end time must be after start time".to_string(),
            ));
        }
    }

    sqlx::query!(
        "DELETE FROM app.availability_rules WHERE specialist_id = $1",
        specialist_id
    )
    .execute(&mut **tx)
    .await?;

    for rule in rules {
        sqlx::query!(
            r#"
            INSERT INTO app.availability_rules (
              specialist_id, weekday, start_minute, end_minute
            )
            VALUES ($1,$2,$3,$4)
            "#,
            specialist_id,
            rule.weekday,
            rule.start_minute,
            rule.end_minute
        )
        .execute(&mut **tx)
        .await?;
    }

    let rows = sqlx::query_as!(
        AvailabilityRuleDto,
        r#"
        SELECT id, weekday, start_minute, end_minute
        FROM app.availability_rules
        WHERE specialist_id = $1
        ORDER BY weekday, start_minute
        "#,
        specialist_id
    )
    .fetch_all(&mut **tx)
    .await?;

    Ok(rows)
}

pub async fn add_exception(
    tx: &mut Transaction<'_, Postgres>,
    specialist_id: Uuid,
    payload: AvailabilityExceptionRequest,
) -> Result<Uuid, ApiError> {
    if payload.start_minute.is_some() != payload.end_minute.is_some() {
        return Err(ApiError::Validation(
            "both start and end time are required for a partial-day exception".to_string(),
        ));
    }
    if payload
        .start_minute
        .zip(payload.end_minute)
        .is_some_and(|(start, end)| end <= start)
    {
        return Err(ApiError::Validation(
            "exception end time must be after start time".to_string(),
        ));
    }

    let row = sqlx::query!(
        r#"
        INSERT INTO app.availability_exceptions (
          specialist_id, on_date, is_available,
          start_minute, end_minute, reason
        )
        VALUES ($1,$2,$3,$4,$5,$6)
        RETURNING id
        "#,
        specialist_id,
        payload.on_date,
        payload.is_available,
        payload.start_minute,
        payload.end_minute,
        payload.reason
    )
    .fetch_one(&mut **tx)
    .await?;

    Ok(row.id)
}

pub async fn complete_consultation(
    tx: &mut Transaction<'_, Postgres>,
    cipher: &ContentCipher,
    ctx: &RequestContext,
    specialist_id: Uuid,
    booking_id: Uuid,
    expected_version: i32,
    payload: CompleteConsultRequest,
) -> Result<(), ApiError> {
    let booking = sqlx::query!(
        r#"
        SELECT status::text AS "status!", version
        FROM app.bookings
        WHERE id = $1 AND specialist_id = $2
        FOR UPDATE
        "#,
        booking_id,
        specialist_id
    )
    .fetch_optional(&mut **tx)
    .await?
    .ok_or(ApiError::NotFound)?;

    if booking.status.as_str() != "in_progress" {
        return Err(ApiError::Conflict(
            "only an active consultation can be completed".to_string(),
        ));
    }
    if booking.version != expected_version {
        return Err(ApiError::Conflict(
            "this consultation changed. Refresh and try again.".to_string(),
        ));
    }

    let (summary, version) = cipher.encrypt(&payload.summary)?;
    let self_care = payload
        .self_care_plan
        .as_deref()
        .map(|value| cipher.encrypt(value).map(|(blob, _)| blob))
        .transpose()?;

    sqlx::query!(
        r#"
        INSERT INTO app.consult_outcomes (
          booking_id, summary_cipher, self_care_plan_cipher,
          cipher_key_version, referral_note, escalated, product_suggestions
        )
        VALUES ($1,$2,$3,$4,$5,$6,$7)
        ON CONFLICT (booking_id) DO UPDATE SET
          summary_cipher = EXCLUDED.summary_cipher,
          self_care_plan_cipher = EXCLUDED.self_care_plan_cipher,
          cipher_key_version = EXCLUDED.cipher_key_version,
          referral_note = EXCLUDED.referral_note,
          escalated = EXCLUDED.escalated,
          product_suggestions = EXCLUDED.product_suggestions
        "#,
        booking_id,
        summary,
        self_care,
        version,
        payload.referral_note,
        payload.escalated,
        &payload.product_suggestions
    )
    .execute(&mut **tx)
    .await?;

    sqlx::query!(
        r#"
        UPDATE app.bookings
           SET status = 'completed'
         WHERE id = $1 AND specialist_id = $2 AND version = $3
        "#,
        booking_id,
        specialist_id,
        expected_version
    )
    .execute(&mut **tx)
    .await
    .map_err(map_transition_error)?;

    sqlx::query!(
        r#"
        INSERT INTO app.audit_log (
          actor_user_id, actor_role, specialist_id, action,
          entity_type, entity_id, after, request_id
        )
        VALUES (
          $1, app.current_role_name(), $2, 'consult.completed',
          'booking', $3,
          jsonb_build_object('escalated', $4::boolean),
          current_setting('app.request_id', true)
        )
        "#,
        ctx.user_id(),
        specialist_id,
        booking_id,
        payload.escalated
    )
    .execute(&mut **tx)
    .await?;

    sqlx::query!(
        r#"
        INSERT INTO app.outbox (topic, aggregate_id, payload)
        VALUES (
          'consult.completed', $1,
          jsonb_build_object('booking_id', $1::uuid, 'specialist_id', $2::uuid)
        )
        "#,
        booking_id,
        specialist_id
    )
    .execute(&mut **tx)
    .await?;

    Ok(())
}

fn map_transition_error(error: sqlx::Error) -> ApiError {
    match &error {
        sqlx::Error::Database(database) => match database.code().as_deref() {
            Some("23514") => ApiError::Validation(
                "that consultation status change is not allowed".to_string(),
            ),
            Some("42501") => ApiError::Forbidden,
            _ => ApiError::Database(error),
        },
        _ => ApiError::Database(error),
    }
}
