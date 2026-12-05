use serde::{Deserialize, Serialize};
use uuid::Uuid;
use validator::Validate;

#[derive(Debug, Deserialize, Serialize, Validate)]
pub struct CreateQuoteRequest {
    pub address_id: Uuid,
    pub payment_method: PaymentMethod,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum PaymentMethod {
    MtnMomo,
    AirtelMoney,
    CashOnDelivery,
}
impl PaymentMethod {
    pub fn as_db(&self) -> &'static str {
        match self {
            Self::MtnMomo => "mtn_momo",
            Self::AirtelMoney => "airtel_money",
            Self::CashOnDelivery => "cash_on_delivery",
        }
    }
}
#[derive(Debug, Serialize, Deserialize)]
pub struct QuoteVendorTotal {
    pub vendor_id: Uuid,
    pub vendor_name: String,
    pub subtotal_ugx: i64,
    pub delivery_fee_ugx: i64,
    pub total_ugx: i64,
}
#[derive(Debug, Serialize, Deserialize)]
pub struct QuoteLine {
    pub variant_id: Uuid,
    pub product_id: Uuid,
    pub vendor_id: Uuid,
    pub product_name: String,
    pub variant_label: String,
    pub qty: i32,
    pub unit_price_ugx: i64,
    pub line_total_ugx: i64,
}
#[derive(Debug, Serialize, Deserialize)]
pub struct CreateQuoteResponse {
    pub quote_id: Uuid,
    pub expires_at: chrono::DateTime<chrono::Utc>,
    pub requires_human_confirmation: bool,
    pub lines: Vec<QuoteLine>,
    pub per_vendor: Vec<QuoteVendorTotal>,
    pub grand_total_ugx: i64,
}
#[derive(Debug, Serialize)]
pub struct ConfirmQuoteResponse {
    pub quote_id: Uuid,
    pub status: String,
    pub confirmed_by_user_at: chrono::DateTime<chrono::Utc>,
}
