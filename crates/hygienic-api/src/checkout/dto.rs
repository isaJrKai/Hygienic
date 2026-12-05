use serde::{Deserialize, Serialize};
use uuid::Uuid;
use validator::Validate;

#[derive(Debug, Deserialize, Serialize, Validate)]
pub struct CheckoutRequest {
    pub quote_id: Uuid,
    #[validate(length(max = 500))]
    pub customer_note: Option<String>,
    #[serde(default = "default_discreet")]
    pub discreet_packaging: bool,
    #[validate(length(min = 10, max = 20))]
    pub payer_phone_e164: String,
}
fn default_discreet() -> bool {
    true
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CheckoutOrderDto {
    pub order_id: Uuid,
    pub order_number: String,
    pub vendor_id: Uuid,
    pub total_ugx: i64,
    pub status: String,
}
#[derive(Debug, Serialize, Deserialize)]
pub struct CheckoutPaymentDto {
    pub payment_id: Uuid,
    pub order_id: Uuid,
    pub provider: String,
    pub our_ref: String,
    pub amount_ugx: i64,
    pub status: String,
}
#[derive(Debug, Serialize, Deserialize)]
pub struct CheckoutResponse {
    pub orders: Vec<CheckoutOrderDto>,
    pub payments: Vec<CheckoutPaymentDto>,
    pub message: String,
}
