use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine};
use chrono::{Duration, Utc};
use rand::RngCore;
use sqlx::{Postgres, Transaction};
use uuid::Uuid;

use crate::{
    agentapi::dto::*,
    auth::{agent::hash_token, context::RequestContext},
    cart,
    checkout,
    config::Settings,
    error::ApiError,
    http::extract::AgentAuthenticated,
    ids,
    quote,
};

pub async fn create_agent(
    tx: &mut Transaction<'_, Postgres>,
    ctx: &RequestContext,
    payload: CreateAgentRequest,
) -> Result<AgentCreatedDto, ApiError> {
    let owner = ctx.user_id().ok_or(ApiError::Unauthorized)?;
    let allowed_scopes = [
        "catalogue:read",
        "cart:write",
        "quote:read",
        "order:create",
        "order:read",
        "booking:create",
        "booking:read",
    ];

    if payload.scopes.is_empty()
        || payload
            .scopes
            .iter()
            .any(|scope| !allowed_scopes.contains(&scope.as_str()))
    {
        return Err(ApiError::Validation(
            "one or more agent scopes are invalid".to_string(),
        ));
    }

    if payload.allowed_payment_methods.iter().any(|method| {
        !matches!(
            method.as_str(),
            "mtn_momo" | "airtel_money" | "cash_on_delivery"
        )
    }) {
        return Err(ApiError::Validation(
            "agent payment method is invalid".to_string(),
        ));
    }

    let mut secret = [0u8; 32];
    rand::rngs::OsRng.fill_bytes(&mut secret);
    let token = format!("hyg_agent_{}", URL_SAFE_NO_PAD.encode(secret));
    let client_id = ids::agent_client_id();
    let id = Uuid::new_v4();
    let expires_at = Utc::now() + Duration::days(payload.expires_in_days);

    sqlx::query!(
        r#"
        INSERT INTO app.agents (
          id, owner_user_id, name, client_id, token_hash, scopes,
          per_order_limit_ugx, daily_limit_ugx, requires_confirmation,
          allowed_payment_methods, expires_at
        )
        VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9,$10,$11)
        "#,
        id,
        owner,
        payload.name,
        client_id,
        hash_token(&token),
        &payload.scopes,
        payload.per_order_limit_ugx,
        payload.daily_limit_ugx,
        payload.requires_confirmation,
        &payload.allowed_payment_methods,
        expires_at
    )
    .execute(&mut **tx)
    .await
    .map_err(|error| match &error {
        sqlx::Error::Database(database)
            if database.code().as_deref() == Some("23514") =>
        {
            ApiError::Validation(database.message().to_string())
        }
        _ => ApiError::Database(error),
    })?;

    Ok(AgentCreatedDto {
        id,
        client_id,
        token,
        scopes: payload.scopes,
        expires_at,
    })
}

pub async fn list_agents(
    tx: &mut Transaction<'_, Postgres>,
) -> Result<Vec<AgentSummaryDto>, ApiError> {
    Ok(sqlx::query_as!(
        AgentSummaryDto,
        r#"
        SELECT id, name, client_id, scopes, per_order_limit_ugx,
               daily_limit_ugx, requires_confirmation, status,
               expires_at, last_used_at
        FROM app.agents
        ORDER BY created_at DESC
        "#
    )
    .fetch_all(&mut **tx)
    .await?)
}

pub async fn revoke_agent(
    tx: &mut Transaction<'_, Postgres>,
    agent_id: Uuid,
) -> Result<(), ApiError> {
    let changed = sqlx::query!(
        r#"
        UPDATE app.agents
           SET status = 'revoked', revoked_at = now()
         WHERE id = $1 AND status <> 'revoked'
        "#,
        agent_id
    )
    .execute(&mut **tx)
    .await?
    .rows_affected();

    if changed != 1 {
        return Err(ApiError::NotFound);
    }
    Ok(())
}

pub async fn agent_cart(
    tx: &mut Transaction<'_, Postgres>,
    ctx: &RequestContext,
) -> Result<cart::dto::CartDto, ApiError> {
    let user = ctx.user_id().ok_or(ApiError::Unauthorized)?;
    let agent = ctx.agent_id().ok_or(ApiError::Unauthorized)?;

    let cart_id = sqlx::query!(
        r#"
        INSERT INTO app.carts (user_id, agent_id)
        VALUES ($1,$2)
        ON CONFLICT DO NOTHING
        RETURNING id
        "#,
        user,
        agent
    )
    .fetch_optional(&mut **tx)
    .await?
    .map(|row| row.id);

    let cart_id = match cart_id {
        Some(id) => id,
        None => {
            sqlx::query!(
                "SELECT id FROM app.carts WHERE user_id = $1 AND agent_id = $2 LIMIT 1",
                user,
                agent
            )
            .fetch_one(&mut **tx)
            .await?
            .id
        }
    };

    cart::repo::cart_detail(tx, cart_id).await
}

pub async fn upsert_agent_item(
    tx: &mut Transaction<'_, Postgres>,
    ctx: &RequestContext,
    payload: AgentCartItemRequest,
) -> Result<cart::dto::CartDto, ApiError> {
    let cart = agent_cart(tx, ctx).await?;
    cart::repo::upsert_item(tx, cart.cart_id, payload.variant_id, payload.qty)
        .await?;
    cart::repo::cart_detail(tx, cart.cart_id).await
}

pub async fn create_agent_quote(
    tx: &mut Transaction<'_, Postgres>,
    settings: &Settings,
    actor: &AgentAuthenticated,
    payload: AgentQuoteRequest,
) -> Result<quote::dto::CreateQuoteResponse, ApiError> {
    actor.require_scope("quote:read")?;

    if !actor
        .allowed_payment_methods
        .iter()
        .any(|method| method == payload.payment_method.as_db())
    {
        return Err(ApiError::Forbidden);
    }

    let response = quote::service::create_quote(
        tx,
        settings,
        &actor.ctx,
        quote::dto::CreateQuoteRequest {
            address_id: payload.address_id,
            payment_method: payload.payment_method,
        },
    )
    .await?;

    sqlx::query!(
        r#"
        INSERT INTO app.agent_actions (
          agent_id, owner_user_id, action, entity_type, entity_id,
          amount_ugx, outcome, request_id
        )
        VALUES (
          app.current_agent_id(), app.current_user_id(), 'quote.create',
          'quote', $1, $2, 'ok', current_setting('app.request_id', true)
        )
        "#,
        response.quote_id,
        response.grand_total_ugx
    )
    .execute(&mut **tx)
    .await?;

    Ok(response)
}

pub async fn agent_checkout(
    tx: &mut Transaction<'_, Postgres>,
    settings: &Settings,
    actor: &AgentAuthenticated,
    payload: AgentCheckoutRequest,
) -> Result<checkout::dto::CheckoutResponse, ApiError> {
    actor.require_scope("order:create")?;

    let quote = sqlx::query!(
        r#"
        SELECT grand_total_ugx, status, confirmed_by_user_at,
               payment_method
        FROM app.quotes
        WHERE id = $1 AND agent_id = app.current_agent_id()
        FOR UPDATE
        "#,
        payload.quote_id
    )
    .fetch_optional(&mut **tx)
    .await?
    .ok_or(ApiError::NotFound)?;

    if !actor
        .allowed_payment_methods
        .iter()
        .any(|method| method == &quote.payment_method)
    {
        return Err(ApiError::Forbidden);
    }

    if actor.requires_confirmation && quote.confirmed_by_user_at.is_none() {
        record_denied(
            tx,
            payload.quote_id,
            quote.grand_total_ugx,
            "needs_confirmation",
        )
        .await?;
        return Err(ApiError::Conflict(
            "the account owner must confirm this quote before checkout".to_string(),
        ));
    }

    if !actor.requires_confirmation {
        sqlx::query!(
            "SELECT app.agent_record_spend(app.current_agent_id(), $1)",
            quote.grand_total_ugx
        )
        .execute(&mut **tx)
        .await
        .map_err(|error| match &error {
            sqlx::Error::Database(database)
                if database.code().as_deref() == Some("42501") =>
            {
                ApiError::Forbidden
            }
            _ => ApiError::Database(error),
        })?;

        if quote.status == "open" {
            sqlx::query!(
                r#"
                UPDATE app.quotes
                   SET status = 'confirmed'
                 WHERE id = $1 AND status = 'open'
                "#,
                payload.quote_id
            )
            .execute(&mut **tx)
            .await?;
        }
    }

    let response = checkout::service::checkout(
        tx,
        settings,
        &actor.ctx,
        checkout::dto::CheckoutRequest {
            quote_id: payload.quote_id,
            customer_note: payload.customer_note,
            discreet_packaging: payload.discreet_packaging,
            payer_phone_e164: payload.payer_phone_e164,
        },
    )
    .await?;

    sqlx::query!(
        r#"
        INSERT INTO app.agent_actions (
          agent_id, owner_user_id, action, entity_type, entity_id,
          amount_ugx, outcome, request_id
        )
        VALUES (
          app.current_agent_id(), app.current_user_id(), 'order.place',
          'quote', $1, $2, 'ok', current_setting('app.request_id', true)
        )
        "#,
        payload.quote_id,
        quote.grand_total_ugx
    )
    .execute(&mut **tx)
    .await?;

    Ok(response)
}

async fn record_denied(
    tx: &mut Transaction<'_, Postgres>,
    quote_id: Uuid,
    amount: i64,
    outcome: &str,
) -> Result<(), ApiError> {
    sqlx::query!(
        r#"
        INSERT INTO app.agent_actions (
          agent_id, owner_user_id, action, entity_type, entity_id,
          amount_ugx, outcome, request_id
        )
        VALUES (
          app.current_agent_id(), app.current_user_id(), 'order.place',
          'quote', $1, $2, $3,
          current_setting('app.request_id', true)
        )
        "#,
        quote_id,
        amount,
        outcome
    )
    .execute(&mut **tx)
    .await?;
    Ok(())
}
