use sqlx::{Postgres, Transaction};
use uuid::Uuid;

use crate::{appointments::dto::*, auth::context::RequestContext, error::ApiError};

fn map_appointment_error(error: sqlx::Error) -> ApiError {
    match &error {
        sqlx::Error::Database(database) => match database.code().as_deref() {
            Some("23P01") => {
                ApiError::Conflict("that appointment time is no longer available".to_string())
            }
            Some("22023") => ApiError::Validation(
                "appointment time or availability range is invalid".to_string(),
            ),
            Some("23514") => {
                ApiError::Validation("that appointment change is not allowed".to_string())
            }
            Some("40001") => {
                ApiError::Conflict("this appointment changed. Refresh and try again.".to_string())
            }
            Some("42501") => ApiError::Forbidden,
            Some("P0002") => ApiError::NotFound,
            _ => ApiError::Database(error),
        },
        _ => ApiError::Database(error),
    }
}

fn member_for_request(
    ctx: &RequestContext,
    requested_member: Option<Uuid>,
) -> Result<Uuid, ApiError> {
    let user_id = ctx.user_id().ok_or(ApiError::Unauthorized)?;
    Ok(requested_member.unwrap_or(user_id))
}

pub async fn slots(
    pool: &sqlx::PgPool,
    offering_id: Uuid,
    query: SlotQuery,
) -> Result<Vec<SlotDto>, ApiError> {
    if query.to < query.from || query.to - query.from > chrono::Duration::days(30) {
        return Err(ApiError::Validation(
            "slot range must be between 1 and 30 days".to_string(),
        ));
    }

    sqlx::query_as::<_, SlotDto>(
        r#"
        SELECT slot_start, slot_end
          FROM app.service_offering_available_slots($1, $2, $3)
         ORDER BY slot_start, slot_end
        "#,
    )
    .bind(offering_id)
    .bind(query.from)
    .bind(query.to)
    .fetch_all(pool)
    .await
    .map_err(map_appointment_error)
}

pub async fn list_availability(
    tx: &mut Transaction<'_, Postgres>,
    offering_id: Uuid,
) -> Result<Vec<AvailabilityRuleDto>, ApiError> {
    sqlx::query_as::<_, AvailabilityRuleDto>(
        r#"
        SELECT id, offering_id, member_user_id, weekday, start_minute,
               end_minute, slot_interval_minutes
          FROM app.service_offering_availability_rules
         WHERE offering_id = $1
         ORDER BY member_user_id, weekday, start_minute
        "#,
    )
    .bind(offering_id)
    .fetch_all(&mut **tx)
    .await
    .map_err(map_appointment_error)
}

pub async fn replace_availability(
    tx: &mut Transaction<'_, Postgres>,
    ctx: &RequestContext,
    offering_id: Uuid,
    payload: ReplaceAvailabilityRequest,
) -> Result<Vec<AvailabilityRuleDto>, ApiError> {
    if payload.rules.len() > 100 {
        return Err(ApiError::Validation(
            "no more than 100 weekly availability windows may be saved at once".to_string(),
        ));
    }

    let member_user_id = member_for_request(ctx, payload.member_user_id)?;
    let provider_id = sqlx::query_scalar::<_, Uuid>(
        r#"
        SELECT provider_id
          FROM app.service_offerings
         WHERE id = $1
           AND offering_kind = 'appointment'
           AND source_consult_service_id IS NULL
        "#,
    )
    .bind(offering_id)
    .fetch_optional(&mut **tx)
    .await
    .map_err(map_appointment_error)?
    .ok_or(ApiError::NotFound)?;

    let active_member = sqlx::query_scalar::<_, bool>(
        r#"
        SELECT EXISTS (
          SELECT 1 FROM app.service_provider_members
           WHERE provider_id = $1 AND user_id = $2 AND status = 'active'
        )
        "#,
    )
    .bind(provider_id)
    .bind(member_user_id)
    .fetch_one(&mut **tx)
    .await
    .map_err(map_appointment_error)?;

    if !active_member {
        return Err(ApiError::Validation(
            "availability can only be assigned to an active provider team member".to_string(),
        ));
    }

    let mut windows = payload.rules;
    windows.sort_by_key(|rule| (rule.weekday, rule.start_minute, rule.end_minute));

    let mut previous: Option<(i16, i16)> = None;
    for rule in &windows {
        let interval = rule.slot_interval_minutes.unwrap_or(15);
        if !(0..=6).contains(&rule.weekday)
            || !(0..=1439).contains(&rule.start_minute)
            || !(1..=1440).contains(&rule.end_minute)
            || rule.end_minute <= rule.start_minute
            || !(5..=180).contains(&interval)
        {
            return Err(ApiError::Validation(
                "availability windows need a valid weekday, start, end and 5–180 minute slot interval"
                    .to_string(),
            ));
        }

        if let Some((weekday, previous_end)) = previous {
            if weekday == rule.weekday && rule.start_minute < previous_end {
                return Err(ApiError::Validation(
                    "weekly availability windows for one day cannot overlap".to_string(),
                ));
            }
        }
        previous = Some((rule.weekday, rule.end_minute));
    }

    sqlx::query(
        r#"
        DELETE FROM app.service_offering_availability_rules
         WHERE provider_id = $1 AND offering_id = $2 AND member_user_id = $3
        "#,
    )
    .bind(provider_id)
    .bind(offering_id)
    .bind(member_user_id)
    .execute(&mut **tx)
    .await
    .map_err(map_appointment_error)?;

    for rule in windows {
        sqlx::query(
            r#"
            INSERT INTO app.service_offering_availability_rules (
              provider_id, offering_id, member_user_id, weekday,
              start_minute, end_minute, slot_interval_minutes
            )
            VALUES ($1, $2, $3, $4, $5, $6, $7)
            "#,
        )
        .bind(provider_id)
        .bind(offering_id)
        .bind(member_user_id)
        .bind(rule.weekday)
        .bind(rule.start_minute)
        .bind(rule.end_minute)
        .bind(rule.slot_interval_minutes.unwrap_or(15))
        .execute(&mut **tx)
        .await
        .map_err(map_appointment_error)?;
    }

    list_availability(tx, offering_id).await
}

pub async fn add_availability_exception(
    tx: &mut Transaction<'_, Postgres>,
    ctx: &RequestContext,
    offering_id: Uuid,
    payload: CreateAvailabilityExceptionRequest,
) -> Result<CreatedAvailabilityExceptionDto, ApiError> {
    let member_user_id = member_for_request(ctx, payload.member_user_id)?;
    let start = payload.start_minute;
    let end = payload.end_minute;
    let interval = payload.slot_interval_minutes.unwrap_or(15);

    if start.is_some() != end.is_some()
        || (payload.is_available && start.is_none())
        || start.zip(end).is_some_and(|(start, end)| {
            !(0..=1439).contains(&start) || !(1..=1440).contains(&end) || end <= start
        })
        || !(5..=180).contains(&interval)
        || payload
            .reason
            .as_ref()
            .is_some_and(|reason| reason.len() > 200)
    {
        return Err(ApiError::Validation(
            "the availability exception has an invalid time window, interval or reason".to_string(),
        ));
    }

    let row = sqlx::query(
        r#"
        INSERT INTO app.service_offering_availability_exceptions (
          provider_id, offering_id, member_user_id, on_date, is_available,
          start_minute, end_minute, slot_interval_minutes, reason
        )
        SELECT o.provider_id, o.id, $2, $3, $4, $5, $6, $7, $8
          FROM app.service_offerings o
          JOIN app.service_provider_members m
            ON m.provider_id = o.provider_id
           AND m.user_id = $2
           AND m.status = 'active'
         WHERE o.id = $1
           AND o.offering_kind = 'appointment'
           AND o.source_consult_service_id IS NULL
        RETURNING id
        "#,
    )
    .bind(offering_id)
    .bind(member_user_id)
    .bind(payload.on_date)
    .bind(payload.is_available)
    .bind(start)
    .bind(end)
    .bind(interval)
    .bind(payload.reason.as_deref())
    .fetch_optional(&mut **tx)
    .await
    .map_err(map_appointment_error)?
    .ok_or(ApiError::NotFound)?;

    use sqlx::Row;
    Ok(CreatedAvailabilityExceptionDto {
        id: row
            .try_get("id")
            .map_err(|error| ApiError::Internal(anyhow::anyhow!(error)))?,
    })
}

pub async fn create_appointment(
    tx: &mut Transaction<'_, Postgres>,
    offering_id: Uuid,
    scheduled_start: chrono::DateTime<chrono::Utc>,
) -> Result<CreatedAppointmentDto, ApiError> {
    sqlx::query_as::<_, CreatedAppointmentDto>(
        r#"
        SELECT reservation_id, booking_number, status, scheduled_start,
               scheduled_end, price_ugx, is_free, offering_title
          FROM app.reserve_service_appointment($1, $2)
        "#,
    )
    .bind(offering_id)
    .bind(scheduled_start)
    .fetch_one(&mut **tx)
    .await
    .map_err(map_appointment_error)
}

pub async fn reschedule_appointment(
    tx: &mut Transaction<'_, Postgres>,
    reservation_id: Uuid,
    scheduled_start: chrono::DateTime<chrono::Utc>,
    expected_version: i32,
) -> Result<CreatedAppointmentDto, ApiError> {
    sqlx::query_as::<_, CreatedAppointmentDto>(
        r#"
        SELECT reservation_id, booking_number, status, scheduled_start,
               scheduled_end, price_ugx, is_free, offering_title
          FROM app.reschedule_service_appointment($1, $2, $3)
        "#,
    )
    .bind(reservation_id)
    .bind(scheduled_start)
    .bind(expected_version)
    .fetch_one(&mut **tx)
    .await
    .map_err(map_appointment_error)
}

const APPOINTMENT_SELECT: &str = r#"
  SELECT r.id, r.booking_number, r.provider_id, p.display_name AS provider_name,
         r.offering_id, r.offering_title_snapshot AS offering_title,
         r.location_id,
         r.location_name_snapshot AS location_name,
         r.address_line_snapshot AS address_line,
         r.area_snapshot AS area,
         r.scheduled_start, r.scheduled_end, r.status::text AS status,
         r.price_ugx, r.is_free, r.version,
         prof.display_name AS customer_display_name
    FROM app.service_appointment_reservations r
    JOIN app.service_providers p ON p.id = r.provider_id
    JOIN app.profiles prof ON prof.id = r.customer_user_id
"#;

pub async fn list_my_appointments(
    tx: &mut Transaction<'_, Postgres>,
    ctx: &RequestContext,
) -> Result<Vec<ServiceAppointmentDto>, ApiError> {
    let user_id = ctx.user_id().ok_or(ApiError::Unauthorized)?;
    let rows = sqlx::query_as::<_, ServiceAppointmentDto>(&format!(
        "{APPOINTMENT_SELECT} WHERE r.customer_user_id = $1 ORDER BY r.scheduled_start DESC LIMIT 200"
    ))
    .bind(user_id)
    .fetch_all(&mut **tx)
    .await
    .map_err(map_appointment_error)?;
    Ok(rows)
}

pub async fn list_provider_appointments(
    tx: &mut Transaction<'_, Postgres>,
    provider_id: Uuid,
) -> Result<Vec<ServiceAppointmentDto>, ApiError> {
    let rows = sqlx::query_as::<_, ServiceAppointmentDto>(&format!(
        "{APPOINTMENT_SELECT} WHERE r.provider_id = $1 ORDER BY r.scheduled_start DESC LIMIT 200"
    ))
    .bind(provider_id)
    .fetch_all(&mut **tx)
    .await
    .map_err(map_appointment_error)?;
    Ok(rows)
}

pub async fn update_status(
    tx: &mut Transaction<'_, Postgres>,
    reservation_id: Uuid,
    payload: AppointmentStatusRequest,
) -> Result<(), ApiError> {
    if !matches!(
        payload.status.as_str(),
        "confirmed"
            | "declined"
            | "checked_in"
            | "in_progress"
            | "completed"
            | "cancelled"
            | "no_show"
    ) {
        return Err(ApiError::Validation(
            "unsupported service appointment status".to_string(),
        ));
    }
    if payload.cancel_reason_code.as_deref().is_some_and(|reason| {
        !matches!(
            reason,
            "customer_cancelled" | "provider_unavailable" | "schedule_conflict" | "other"
        )
    }) {
        return Err(ApiError::Validation(
            "unsupported cancellation reason".to_string(),
        ));
    }

    let changed = sqlx::query(
        r#"
        UPDATE app.service_appointment_reservations
           SET status = $2::text::app.service_appointment_status,
               cancel_reason_code = CASE
                 WHEN $2 = 'cancelled' THEN COALESCE($3, 'other')
                 ELSE cancel_reason_code
               END
         WHERE id = $1 AND version = $4
        "#,
    )
    .bind(reservation_id)
    .bind(payload.status)
    .bind(payload.cancel_reason_code)
    .bind(payload.expected_version)
    .execute(&mut **tx)
    .await
    .map_err(map_appointment_error)?
    .rows_affected();

    if changed != 1 {
        return Err(ApiError::Conflict(
            "this appointment changed or is not accessible. Refresh and try again.".to_string(),
        ));
    }

    Ok(())
}
