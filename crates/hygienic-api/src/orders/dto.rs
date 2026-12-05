use serde::Serialize;
use uuid::Uuid;

#[derive(Debug, Serialize)]
pub struct OrderSummaryDto {
    pub id: Uuid,
    pub order_number: String,
    pub vendor_id: Uuid,
    pub vendor_name: String,
    pub status: String,
    pub payment_method: String,
    pub total_ugx: i64,
    pub placed_at: chrono::DateTime<chrono::Utc>,
}

#[derive(Debug, Serialize)]
pub struct OrderItemDto {
    pub product_id: Uuid,
    pub variant_id: Uuid,
    pub product_name: String,
    pub variant_label: String,
    pub unit_price_ugx: i64,
    pub qty: i32,
    pub line_total_ugx: i64,
}

#[derive(Debug, Serialize)]
pub struct OrderPaymentDto {
    pub id: Uuid,
    pub provider: String,
    pub our_ref: String,
    pub amount_ugx: i64,
    pub status: String,
}

#[derive(Debug, Serialize)]
pub struct OrderDetailDto {
    pub id: Uuid,
    pub order_number: String,
    pub vendor_id: Uuid,
    pub vendor_name: String,
    pub status: String,
    pub payment_method: String,
    pub subtotal_ugx: i64,
    pub delivery_fee_ugx: i64,
    pub total_ugx: i64,
    pub address_snapshot: serde_json::Value,
    pub placed_at: chrono::DateTime<chrono::Utc>,
    pub items: Vec<OrderItemDto>,
    pub payments: Vec<OrderPaymentDto>,
}
