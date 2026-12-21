use sqlx::{Postgres, Transaction};
use uuid::Uuid;

use crate::{auth::context::RequestContext, error::ApiError, phone, service_providers::dto::*};

fn normalise_slug(value: &str, maximum: usize) -> Result<String, ApiError> {
    let slug = value.trim().to_ascii_lowercase();
    let valid = (3..=maximum).contains(&slug.len())
        && slug
            .bytes()
            .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-')
        && slug
            .as_bytes()
            .first()
            .is_some_and(u8::is_ascii_alphanumeric)
        && slug
            .as_bytes()
            .last()
            .is_some_and(u8::is_ascii_alphanumeric)
        && !slug.contains("--");
    if !valid {
        return Err(ApiError::Validation(
            "use a 3-character minimum URL slug with lowercase letters, numbers and single hyphens"
                .to_string(),
        ));
    }
    Ok(slug)
}

fn validate_kind(value: &str) -> Result<&'static str, ApiError> {
    match value {
        "individual" => Ok("individual"),
        "organisation" => Ok("organisation"),
        _ => Err(ApiError::Validation(
            "provider_kind must be individual or organisation".to_string(),
        )),
    }
}

fn validate_offering_kind(value: &str) -> Result<&'static str, ApiError> {
    match value {
        "appointment" => Ok("appointment"),
        "class" => Ok("class"),
        "activity" => Ok("activity"),
        _ => Err(ApiError::Validation(
            "offering_kind must be appointment, class or activity".to_string(),
        )),
    }
}

fn validate_delivery_mode(value: &str) -> Result<&'static str, ApiError> {
    match value {
        "in_person" => Ok("in_person"),
        "phone" => Ok("phone"),
        "chat" => Ok("chat"),
        "voice" => Ok("voice"),
        "video" => Ok("video"),
        _ => Err(ApiError::Validation(
            "delivery_mode must be in_person, phone, chat, voice or video".to_string(),
        )),
    }
}

fn validate_booking_confirmation_mode(value: &str) -> Result<&'static str, ApiError> {
    match value {
        "instant" => Ok("instant"),
        "provider_approval" => Ok("provider_approval"),
        _ => Err(ApiError::Validation(
            "booking_confirmation_mode must be instant or provider_approval".to_string(),
        )),
    }
}

fn validate_price(price_ugx: i64, is_free: bool) -> Result<(), ApiError> {
    if !(0..=50_000_000).contains(&price_ugx)
        || (is_free && price_ugx != 0)
        || (!is_free && price_ugx < 1_000)
    {
        return Err(ApiError::Validation(
            "free offerings must cost UGX 0; paid offerings must cost between UGX 1,000 and UGX 50,000,000"
                .to_string(),
        ));
    }
    Ok(())
}

fn provider_select() -> &'static str {
    r#"
      SELECT id, slug::text AS slug, provider_kind::text AS provider_kind,
             display_name, summary, description, status::text AS status,
             public_phone_e164, public_email::text AS public_email, created_at
        FROM app.service_providers
    "#
}

pub async fn create_provider(
    tx: &mut Transaction<'_, Postgres>,
    ctx: &RequestContext,
    payload: CreateServiceProviderRequest,
) -> Result<ServiceProviderDto, ApiError> {
    let user_id = ctx.user_id().ok_or(ApiError::Unauthorized)?;
    let slug = normalise_slug(&payload.slug, 50)?;
    let provider_kind = validate_kind(&payload.provider_kind)?;
    let public_phone = payload
        .public_phone_e164
        .as_deref()
        .map(phone::normalise_ug)
        .transpose()?;

    let row = sqlx::query_as::<_, ServiceProviderDto>(
        r#"
        INSERT INTO app.service_providers (
          slug, provider_kind, display_name, summary, description,
          owner_user_id, public_phone_e164, public_email
        )
        VALUES ($1::text, $2::text::app.service_provider_kind, $3, $4, $5, $6, $7, $8)
        RETURNING id, slug::text AS slug, provider_kind::text AS provider_kind,
                  display_name, summary, description, status::text AS status,
                  public_phone_e164, public_email::text AS public_email, created_at
        "#,
    )
    .bind(&slug)
    .bind(provider_kind)
    .bind(payload.display_name.trim())
    .bind(payload.summary.as_deref())
    .bind(payload.description.as_deref())
    .bind(user_id)
    .bind(public_phone)
    .bind(payload.public_email.as_deref())
    .fetch_one(&mut **tx)
    .await
    .map_err(|error| match &error {
        sqlx::Error::Database(database)
            if database.constraint() == Some("service_providers_slug_key") =>
        {
            ApiError::Conflict("that provider address is already taken".to_string())
        }
        _ => ApiError::Database(error),
    })?;

    sqlx::query(
        r#"
        INSERT INTO app.service_provider_members(provider_id, user_id, member_role, status)
        VALUES ($1, $2, 'owner', 'active')
        "#,
    )
    .bind(row.id)
    .bind(user_id)
    .execute(&mut **tx)
    .await?;

    Ok(row)
}

pub async fn list_my_providers(
    tx: &mut Transaction<'_, Postgres>,
    ctx: &RequestContext,
) -> Result<Vec<MyServiceProviderDto>, ApiError> {
    let user_id = ctx.user_id().ok_or(ApiError::Unauthorized)?;
    let rows = sqlx::query_as::<_, MyServiceProviderDto>(
        r#"
        SELECT p.id, p.slug::text AS slug, p.provider_kind::text AS provider_kind,
               p.display_name, p.summary, p.status::text AS status,
               m.member_role::text AS member_role, p.created_at
          FROM app.service_provider_members m
          JOIN app.service_providers p ON p.id = m.provider_id
         WHERE m.user_id = $1
           AND m.status = 'active'
           AND p.deleted_at IS NULL
         ORDER BY p.created_at DESC, p.display_name
        "#,
    )
    .bind(user_id)
    .fetch_all(&mut **tx)
    .await?;

    Ok(rows)
}

pub async fn get_workspace_profile(
    tx: &mut Transaction<'_, Postgres>,
    provider_id: Uuid,
) -> Result<Option<ServiceProviderProfileDto>, ApiError> {
    let provider = sqlx::query_as::<_, ServiceProviderDto>(&format!(
        "{} WHERE id = $1 AND deleted_at IS NULL AND app.is_service_provider_member(id)",
        provider_select()
    ))
    .bind(provider_id)
    .fetch_optional(&mut **tx)
    .await?;

    let Some(provider) = provider else {
        return Ok(None);
    };

    let locations = sqlx::query_as::<_, ServiceProviderLocationDto>(
        r#"
        SELECT id, provider_id, slug::text AS slug, name, address_line,
               area, district, region, country_code, latitude, longitude,
               public_phone_e164, timezone, is_primary
          FROM app.service_provider_locations
         WHERE provider_id = $1 AND is_active
         ORDER BY is_primary DESC, name
        "#,
    )
    .bind(provider_id)
    .fetch_all(&mut **tx)
    .await?;

    let offerings = sqlx::query_as::<_, ServiceOfferingDto>(
        r#"
        SELECT id, provider_id, location_id, slug::text AS slug, title,
               offering_kind::text AS offering_kind, summary, description,
               delivery_mode::text AS delivery_mode, duration_minutes,
               price_ugx, is_free, requires_booking, booking_confirmation_mode, capacity,
               publication_status::text AS publication_status, published_at
          FROM app.service_offerings
         WHERE provider_id = $1
           AND source_consult_service_id IS NULL
         ORDER BY title
        "#,
    )
    .bind(provider_id)
    .fetch_all(&mut **tx)
    .await?;

    Ok(Some(ServiceProviderProfileDto {
        provider,
        locations,
        offerings,
    }))
}

pub async fn get_public_profile(
    pool: &sqlx::PgPool,
    slug: &str,
) -> Result<Option<ServiceProviderProfileDto>, ApiError> {
    let provider = sqlx::query_as::<_, ServiceProviderDto>(&format!(
        "{} WHERE slug::text = lower($1) AND status = 'approved' AND deleted_at IS NULL",
        provider_select()
    ))
    .bind(slug.trim())
    .fetch_optional(pool)
    .await?;

    let Some(provider) = provider else {
        return Ok(None);
    };

    let locations = sqlx::query_as::<_, ServiceProviderLocationDto>(
        r#"
        SELECT id, provider_id, slug::text AS slug, name, address_line,
               area, district, region, country_code, latitude, longitude,
               public_phone_e164, timezone, is_primary
          FROM app.service_provider_locations
         WHERE provider_id = $1
           AND is_active
           AND country_code = 'UG'
           AND lower(trim(COALESCE(district, ''))) = 'kampala'
         ORDER BY is_primary DESC, name
        "#,
    )
    .bind(provider.id)
    .fetch_all(pool)
    .await?;

    let offerings = sqlx::query_as::<_, ServiceOfferingDto>(
        r#"
        SELECT id, provider_id, location_id, slug::text AS slug, title,
               offering_kind::text AS offering_kind, summary, description,
               delivery_mode::text AS delivery_mode, duration_minutes,
               price_ugx, is_free, requires_booking, booking_confirmation_mode, capacity,
               publication_status::text AS publication_status, published_at
          FROM app.service_offerings
         WHERE provider_id = $1
           AND publication_status = 'published'
           AND EXISTS (
             SELECT 1
               FROM app.service_provider_locations l
              WHERE l.provider_id = app.service_offerings.provider_id
                AND l.id = app.service_offerings.location_id
                AND l.is_active
                AND l.country_code = 'UG'
                AND lower(trim(COALESCE(l.district, ''))) = 'kampala'
           )
         ORDER BY title
        "#,
    )
    .bind(provider.id)
    .fetch_all(pool)
    .await?;

    Ok(Some(ServiceProviderProfileDto {
        provider,
        locations,
        offerings,
    }))
}

pub async fn update_provider(
    tx: &mut Transaction<'_, Postgres>,
    provider_id: Uuid,
    payload: UpdateServiceProviderRequest,
) -> Result<ServiceProviderDto, ApiError> {
    let public_phone = payload
        .public_phone_e164
        .as_deref()
        .map(phone::normalise_ug)
        .transpose()?;

    // Lock/update a linked specialist first; its BEFORE trigger mirrors the
    // public fields back to the provider. This preserves one lock order across
    // the existing specialist workspace and the new provider API.
    sqlx::query(
        r#"
        UPDATE app.specialists
           SET display_name = COALESCE($2, display_name),
               headline = COALESCE($3, headline),
               bio = COALESCE($4, bio)
         WHERE provider_id = $1
        "#,
    )
    .bind(provider_id)
    .bind(payload.display_name.as_deref().map(str::trim))
    .bind(payload.summary.as_deref())
    .bind(payload.description.as_deref())
    .execute(&mut **tx)
    .await?;

    let row = sqlx::query_as::<_, ServiceProviderDto>(
        r#"
        UPDATE app.service_providers
           SET display_name = COALESCE($2, display_name),
               summary = COALESCE($3, summary),
               description = COALESCE($4, description),
               public_phone_e164 = COALESCE($5, public_phone_e164),
               public_email = COALESCE($6::text::extensions.citext, public_email)
         WHERE id = $1 AND deleted_at IS NULL
        RETURNING id, slug::text AS slug, provider_kind::text AS provider_kind,
                  display_name, summary, description, status::text AS status,
                  public_phone_e164, public_email::text AS public_email, created_at
        "#,
    )
    .bind(provider_id)
    .bind(payload.display_name.as_deref().map(str::trim))
    .bind(payload.summary.as_deref())
    .bind(payload.description.as_deref())
    .bind(public_phone)
    .bind(payload.public_email.as_deref())
    .fetch_optional(&mut **tx)
    .await?
    .ok_or(ApiError::NotFound)?;

    Ok(row)
}

pub async fn create_location(
    tx: &mut Transaction<'_, Postgres>,
    ctx: &RequestContext,
    provider_id: Uuid,
    payload: CreateServiceProviderLocationRequest,
) -> Result<ServiceProviderLocationDto, ApiError> {
    let slug = normalise_slug(&payload.slug, 50)?;
    if payload.latitude.is_some() != payload.longitude.is_some() {
        return Err(ApiError::Validation(
            "latitude and longitude must be supplied together".to_string(),
        ));
    }
    if payload
        .latitude
        .is_some_and(|value| !(-90.0..=90.0).contains(&value))
        || payload
            .longitude
            .is_some_and(|value| !(-180.0..=180.0).contains(&value))
    {
        return Err(ApiError::Validation(
            "location coordinates are outside valid geographic bounds".to_string(),
        ));
    }

    let _user_id = ctx.user_id().ok_or(ApiError::Unauthorized)?;
    let public_phone = payload
        .public_phone_e164
        .as_deref()
        .map(phone::normalise_ug)
        .transpose()?;
    let country_code = payload
        .country_code
        .unwrap_or_else(|| "UG".to_string())
        .to_ascii_uppercase();

    let has_primary = sqlx::query_scalar::<_, bool>(
        "SELECT EXISTS (SELECT 1 FROM app.service_provider_locations WHERE provider_id = $1 AND is_primary)",
    )
    .bind(provider_id)
    .fetch_one(&mut **tx)
    .await?;
    let is_primary = payload.is_primary || !has_primary;

    if is_primary {
        sqlx::query(
            "UPDATE app.service_provider_locations SET is_primary = false WHERE provider_id = $1 AND is_primary",
        )
        .bind(provider_id)
        .execute(&mut **tx)
        .await?;
    }

    let row = sqlx::query_as::<_, ServiceProviderLocationDto>(
        r#"
        INSERT INTO app.service_provider_locations (
          provider_id, slug, name, address_line, area, district, region,
          country_code, latitude, longitude, public_phone_e164, timezone, is_primary
        )
        VALUES (
          $1, $2::text, $3, $4, $5, $6, $7,
          $8, $9, $10, $11, COALESCE($12, 'Africa/Kampala'), $13
        )
        RETURNING id, provider_id, slug::text AS slug, name, address_line,
                  area, district, region, country_code, latitude, longitude,
                  public_phone_e164, timezone, is_primary
        "#,
    )
    .bind(provider_id)
    .bind(slug)
    .bind(payload.name.trim())
    .bind(payload.address_line.trim())
    .bind(payload.area.as_deref())
    .bind(payload.district.as_deref())
    .bind(payload.region.as_deref())
    .bind(country_code)
    .bind(payload.latitude)
    .bind(payload.longitude)
    .bind(public_phone)
    .bind(payload.timezone.as_deref())
    .bind(is_primary)
    .fetch_one(&mut **tx)
    .await
    .map_err(|error| match &error {
        sqlx::Error::Database(database)
            if database.constraint() == Some("service_provider_locations_provider_id_slug_key") =>
        {
            ApiError::Conflict("that location address is already used by this provider".to_string())
        }
        _ => ApiError::Database(error),
    })?;

    Ok(row)
}

pub async fn create_offering(
    tx: &mut Transaction<'_, Postgres>,
    ctx: &RequestContext,
    provider_id: Uuid,
    payload: CreateServiceOfferingRequest,
) -> Result<ServiceOfferingDto, ApiError> {
    let slug = normalise_slug(&payload.slug, 60)?;
    let offering_kind = validate_offering_kind(&payload.offering_kind)?;
    let delivery_mode = validate_delivery_mode(&payload.delivery_mode)?;
    if !(5..=600).contains(&payload.duration_minutes) {
        return Err(ApiError::Validation(
            "duration_minutes must be between 5 and 600".to_string(),
        ));
    }
    validate_price(payload.price_ugx, payload.is_free)?;
    let booking_confirmation_mode = validate_booking_confirmation_mode(
        payload
            .booking_confirmation_mode
            .as_deref()
            .unwrap_or("provider_approval"),
    )?;
    if payload
        .capacity
        .is_some_and(|capacity| !(1..=10_000).contains(&capacity))
    {
        return Err(ApiError::Validation(
            "capacity must be between 1 and 10,000".to_string(),
        ));
    }
    let user_id = ctx.user_id().ok_or(ApiError::Unauthorized)?;

    let row = sqlx::query_as::<_, ServiceOfferingDto>(
        r#"
        INSERT INTO app.service_offerings (
          provider_id, location_id, slug, title, offering_kind, summary,
          description, delivery_mode, booking_confirmation_mode, duration_minutes,
          price_ugx, is_free, requires_booking, capacity, publication_status, created_by_user_id
        )
        VALUES (
          $1, $2, $3::text, $4, $5::text::app.service_offering_kind, $6,
          $7, $8::text::app.service_delivery_mode, $9, $10, $11, $12,
          $13, $14, 'draft', $15
        )
        RETURNING id, provider_id, location_id, slug::text AS slug, title,
                  offering_kind::text AS offering_kind, summary, description,
                  delivery_mode::text AS delivery_mode, duration_minutes,
                  price_ugx, is_free, requires_booking, booking_confirmation_mode, capacity,
                  publication_status::text AS publication_status, published_at
        "#,
    )
    .bind(provider_id)
    .bind(payload.location_id)
    .bind(slug)
    .bind(payload.title.trim())
    .bind(offering_kind)
    .bind(payload.summary.as_deref())
    .bind(payload.description.as_deref())
    .bind(delivery_mode)
    .bind(booking_confirmation_mode)
    .bind(payload.duration_minutes)
    .bind(payload.price_ugx)
    .bind(payload.is_free)
    .bind(payload.requires_booking)
    .bind(payload.capacity)
    .bind(user_id)
    .fetch_one(&mut **tx)
    .await
    .map_err(|error| match &error {
        sqlx::Error::Database(database)
            if database.constraint() == Some("service_offerings_provider_id_slug_key") =>
        {
            ApiError::Conflict("that offering address is already used by this provider".to_string())
        }
        _ => ApiError::Database(error),
    })?;

    Ok(row)
}

pub async fn update_offering(
    tx: &mut Transaction<'_, Postgres>,
    offering_id: Uuid,
    payload: UpdateServiceOfferingRequest,
) -> Result<ServiceOfferingDto, ApiError> {
    if let Some(mode) = payload.delivery_mode.as_deref() {
        validate_delivery_mode(mode)?;
    }
    if let Some(mode) = payload.booking_confirmation_mode.as_deref() {
        validate_booking_confirmation_mode(mode)?;
    }
    if let Some(status) = payload.publication_status.as_deref() {
        if !matches!(status, "draft" | "published" | "paused" | "archived") {
            return Err(ApiError::Validation(
                "publication_status must be draft, published, paused or archived".to_string(),
            ));
        }
    }
    if payload
        .duration_minutes
        .is_some_and(|duration| !(5..=600).contains(&duration))
        || payload
            .capacity
            .is_some_and(|capacity| !(1..=10_000).contains(&capacity))
    {
        return Err(ApiError::Validation(
            "duration or capacity is outside its allowed range".to_string(),
        ));
    }

    let existing = sqlx::query_as::<_, ServiceOfferingDto>(
        r#"
        SELECT id, provider_id, location_id, slug::text AS slug, title,
               offering_kind::text AS offering_kind, summary, description,
               delivery_mode::text AS delivery_mode, duration_minutes,
               price_ugx, is_free, requires_booking, booking_confirmation_mode, capacity,
               publication_status::text AS publication_status, published_at
          FROM app.service_offerings
         WHERE id = $1 AND source_consult_service_id IS NULL
         FOR UPDATE
        "#,
    )
    .bind(offering_id)
    .fetch_optional(&mut **tx)
    .await?
    .ok_or(ApiError::NotFound)?;

    let price = payload.price_ugx.unwrap_or(existing.price_ugx);
    let is_free = payload.is_free.unwrap_or(existing.is_free);
    validate_price(price, is_free)?;

    let row = sqlx::query_as::<_, ServiceOfferingDto>(
        r#"
        UPDATE app.service_offerings
           SET title = COALESCE($2, title),
               summary = COALESCE($3, summary),
               description = COALESCE($4, description),
               delivery_mode = COALESCE($5::text::app.service_delivery_mode, delivery_mode),
               duration_minutes = COALESCE($6, duration_minutes),
               price_ugx = $7,
               is_free = $8,
               requires_booking = COALESCE($9, requires_booking),
               capacity = COALESCE($10, capacity),
               location_id = COALESCE($11, location_id),
               booking_confirmation_mode = COALESCE($12, booking_confirmation_mode),
               publication_status = COALESCE($13::text::app.service_offering_status, publication_status),
               published_at = CASE
                 WHEN COALESCE($13::text::app.service_offering_status, publication_status) = 'published'
                   THEN COALESCE(published_at, now())
                 ELSE NULL
               END
         WHERE id = $1 AND source_consult_service_id IS NULL
        RETURNING id, provider_id, location_id, slug::text AS slug, title,
                  offering_kind::text AS offering_kind, summary, description,
                  delivery_mode::text AS delivery_mode, duration_minutes,
                  price_ugx, is_free, requires_booking, booking_confirmation_mode, capacity,
                  publication_status::text AS publication_status, published_at
        "#,
    )
    .bind(offering_id)
    .bind(payload.title.as_deref().map(str::trim))
    .bind(payload.summary.as_deref())
    .bind(payload.description.as_deref())
    .bind(payload.delivery_mode.as_deref())
    .bind(payload.duration_minutes)
    .bind(price)
    .bind(is_free)
    .bind(payload.requires_booking)
    .bind(payload.capacity)
    .bind(payload.location_id)
    .bind(payload.booking_confirmation_mode.as_deref())
    .bind(payload.publication_status.as_deref())
    .fetch_optional(&mut **tx)
    .await?
    .ok_or(ApiError::NotFound)?;

    Ok(row)
}

const PUBLIC_SERVICE_OFFERING_SELECT: &str = r#"
    SELECT o.id, o.provider_id,
           p.slug::text AS provider_slug,
           p.display_name AS provider_name,
           p.provider_kind::text AS provider_kind,
           o.slug::text AS offering_slug,
           o.title,
           o.offering_kind::text AS offering_kind,
           o.summary, o.description,
           o.delivery_mode::text AS delivery_mode,
           o.duration_minutes, o.price_ugx, o.is_free,
           o.requires_booking, o.booking_confirmation_mode,
           l.id AS location_id, l.name AS location_name,
           l.address_line, l.area, l.district, l.timezone
      FROM app.service_offerings o
      JOIN app.service_providers p ON p.id = o.provider_id
      JOIN app.service_provider_locations l
        ON l.provider_id = o.provider_id AND l.id = o.location_id
     WHERE o.offering_kind = 'appointment'
       AND o.requires_booking
       AND o.source_consult_service_id IS NULL
       AND o.publication_status = 'published'
       AND p.status = 'approved'
       AND p.deleted_at IS NULL
       AND l.is_active
       AND l.country_code = 'UG'
       AND lower(trim(COALESCE(l.district, ''))) = 'kampala'
"#;

pub async fn list_public_service_offerings(
    pool: &sqlx::PgPool,
    query: ServiceOfferingSearchQuery,
) -> Result<Vec<PublicServiceOfferingDto>, ApiError> {
    let q = query
        .q
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty());
    let area = query
        .area
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty());

    if q.as_ref().is_some_and(|value| value.chars().count() > 100)
        || area
            .as_ref()
            .is_some_and(|value| value.chars().count() > 100)
    {
        return Err(ApiError::Validation(
            "service search text and area must be 100 characters or fewer".to_string(),
        ));
    }

    let limit = query.limit.unwrap_or(24).clamp(1, 50);
    let offset = query.offset.unwrap_or(0).max(0);

    let rows = sqlx::query_as::<_, PublicServiceOfferingDto>(&format!(
        "{PUBLIC_SERVICE_OFFERING_SELECT}
         AND (
           $1::text IS NULL
           OR o.title ILIKE '%' || $1 || '%'
           OR p.display_name ILIKE '%' || $1 || '%'
           OR COALESCE(o.summary, '') ILIKE '%' || $1 || '%'
           OR COALESCE(l.area, '') ILIKE '%' || $1 || '%'
         )
         AND ($2::text IS NULL OR lower(trim(COALESCE(l.area, ''))) = lower(trim($2)))
         ORDER BY o.published_at DESC NULLS LAST, o.title, p.display_name
         LIMIT $3 OFFSET $4"
    ))
    .bind(q)
    .bind(area)
    .bind(limit)
    .bind(offset)
    .fetch_all(pool)
    .await?;

    Ok(rows)
}

pub async fn get_public_service_offering(
    pool: &sqlx::PgPool,
    offering_id: Uuid,
) -> Result<Option<PublicServiceOfferingDto>, ApiError> {
    let row = sqlx::query_as::<_, PublicServiceOfferingDto>(&format!(
        "{PUBLIC_SERVICE_OFFERING_SELECT} AND o.id = $1"
    ))
    .bind(offering_id)
    .fetch_optional(pool)
    .await?;

    Ok(row)
}
