use serde::{Deserialize, Serialize};
use uuid::Uuid;
use validator::Validate;

#[derive(Debug, Deserialize, Validate)]
pub struct CreateAgentRequest {
    #[validate(length(min = 2, max = 80))]
    pub name: String,
    pub scopes: Vec<String>,
    #[validate(range(min = 0, max = 50_000_000))]
    pub per_order_limit_ugx: i64,
    #[validate(range(min = 0, max = 250_000_000))]
    pub daily_limit_ugx: i64,
    #[serde(default = "default_confirmation")]
    pub requires_confirmation: bool,
    pub allowed_payment_methods: Vec<String>,
    #[validate(range(min = 1, max = 365))]
    pub expires_in_days: i64,
}

fn default_confirmation() -> bool {
    true
}

#[derive(Debug, Serialize)]
pub struct AgentCreatedDto {
    pub id: Uuid,
    pub client_id: String,
    pub token: String,
    pub scopes: Vec<String>,
    pub expires_at: chrono::DateTime<chrono::Utc>,
}

#[derive(Debug, Serialize)]
pub struct AgentSummaryDto {
    pub id: Uuid,
    pub name: String,
    pub client_id: String,
    pub scopes: Vec<String>,
    pub per_order_limit_ugx: i64,
    pub daily_limit_ugx: i64,
    pub requires_confirmation: bool,
    pub status: String,
    pub expires_at: chrono::DateTime<chrono::Utc>,
    pub last_used_at: Option<chrono::DateTime<chrono::Utc>>,
}

#[derive(Debug, Deserialize, Serialize, Validate)]
pub struct AgentCartItemRequest {
    pub variant_id: Uuid,
    #[validate(range(min = 1, max = 50))]
    pub qty: i32,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct AgentQuoteRequest {
    pub address_id: Uuid,
    pub payment_method: crate::quote::dto::PaymentMethod,
}

#[derive(Debug, Deserialize, Serialize, Validate)]
pub struct AgentCheckoutRequest {
    pub quote_id: Uuid,
    pub payer_phone_e164: String,
    #[serde(default = "default_discreet")]
    pub discreet_packaging: bool,
    #[validate(length(max = 500))]
    pub customer_note: Option<String>,
}

fn default_discreet() -> bool {
    true
}
