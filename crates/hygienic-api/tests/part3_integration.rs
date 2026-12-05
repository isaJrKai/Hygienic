use std::env;

use hygienic_api::{
    agentapi::{dto::AgentCheckoutRequest, service::agent_checkout},
    auth::{
        agent::authenticate_agent,
        context::{Actor, RequestContext},
    },
    config::Settings,
    db::{idempotency, pool::build_pool, rls::set_request_context},
    error::ApiError,
    http::extract::AgentAuthenticated,
};
use sqlx::{postgres::PgPoolOptions, PgPool};
use uuid::Uuid;

async fn test_pool() -> PgPool {
    let url = env::var("DATABASE_URL").expect("DATABASE_URL must point to local Supabase");
    PgPoolOptions::new()
        .max_connections(2)
        .connect(&url)
        .await
        .expect("connect to local Supabase as hygienic_app")
}

fn agent_context(agent_id: Uuid, owner_user_id: Uuid) -> RequestContext {
    RequestContext {
        request_id: Uuid::new_v4(),
        actor: Actor::Agent {
            owner_user_id,
            agent_id,
            role: "shopper".to_string(),
        },
    }
}

#[tokio::test]
#[ignore = "requires local Supabase and Part 3 fixtures"]
async fn revoked_agent_token_is_rejected() {
    let pool = test_pool().await;
    let result = authenticate_agent(
        &pool,
        "hyg_agent_fixture_revoked",
        Uuid::new_v4(),
    )
    .await;
    assert!(matches!(result, Err(ApiError::Unauthorized)));
}

#[tokio::test]
#[ignore = "requires local Supabase and Part 3 fixtures"]
async fn agent_without_order_scope_cannot_checkout() {
    let pool = test_pool().await;
    let agent = authenticate_agent(
        &pool,
        "hyg_agent_fixture_limited",
        Uuid::new_v4(),
    )
    .await
    .expect("active fixture agent should authenticate");
    assert!(matches!(
        agent.require_scope("order:create"),
        Err(ApiError::Forbidden)
    ));
}

#[tokio::test]
#[ignore = "requires local Supabase and Part 3 fixtures"]
async fn unconfirmed_agent_quote_is_blocked_when_owner_confirmation_is_required() {
    let pool = test_pool().await;
    let settings = Settings::from_env().expect("test settings");
    let actor = AgentAuthenticated {
        ctx: agent_context(
            Uuid::parse_str("70000000-0000-0000-0000-00000000000a").unwrap(),
            Uuid::parse_str("00000000-0000-0000-0000-00000000000a").unwrap(),
        ),
        scopes: vec!["order:create".to_string()],
        per_order_limit_ugx: 10_000,
        requires_confirmation: true,
        allowed_payment_methods: vec!["mtn_momo".to_string()],
    };
    let mut tx = pool.begin().await.expect("begin transaction");
    set_request_context(&mut tx, &actor.ctx)
        .await
        .expect("set agent RLS context");

    let result = agent_checkout(
        &mut tx,
        &settings,
        &actor,
        AgentCheckoutRequest {
            quote_id: Uuid::parse_str("72000000-0000-0000-0000-00000000000a").unwrap(),
            payer_phone_e164: "+256700000001".to_string(),
            discreet_packaging: true,
            customer_note: None,
        },
    )
    .await;

    assert!(matches!(result, Err(ApiError::Conflict(_))));
    tx.rollback().await.expect("rollback test transaction");
}

#[tokio::test]
#[ignore = "requires local Supabase and Part 3 fixtures"]
async fn idempotent_booking_replay_returns_saved_response_without_second_reservation() {
    let pool = test_pool().await;
    let user_id = Uuid::parse_str("00000000-0000-0000-0000-00000000000e").unwrap();
    let ctx = RequestContext {
        request_id: Uuid::new_v4(),
        actor: Actor::User {
            user_id,
            role: Some("shopper".to_string()),
            vendor_id: None,
            specialist_id: None,
        },
    };
    let key = "part3-booking-replay-0001";
    let hash = idempotency::request_hash(
        br#"{"service_id":"fixture-service","scheduled_start":"2027-01-12T10:00:00+03:00"}"#,
    );
    let response = serde_json::json!({
        "booking_id": "52000000-0000-0000-0000-00000000000a",
        "booking_number": "CON-ABC234",
        "status": "confirmed"
    });

    let mut first = pool.begin().await.expect("begin first request");
    set_request_context(&mut first, &ctx)
        .await
        .expect("set shopper context");
    assert!(
        idempotency::reserve(&mut first, &ctx, key, &hash)
            .await
            .expect("reserve first request")
            .is_none()
    );
    idempotency::store_response(&mut first, &ctx, key, 201, &response)
        .await
        .expect("store booking response");
    first.commit().await.expect("commit first request");

    let mut replay = pool.begin().await.expect("begin replay");
    set_request_context(&mut replay, &ctx)
        .await
        .expect("set shopper context");
    let saved = idempotency::reserve(&mut replay, &ctx, key, &hash)
        .await
        .expect("replay idempotency key")
        .expect("saved response must be returned");
    assert_eq!(saved, response);
    replay.rollback().await.expect("rollback replay transaction");
}
