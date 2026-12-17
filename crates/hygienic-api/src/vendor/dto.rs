use serde::{Deserialize, Serialize};
use uuid::Uuid;
use validator::Validate;

#[derive(Debug, Deserialize, Validate)]
pub struct CreateVendorRequest {
    #[validate(length(min = 2, max = 100))]
    pub name: String,
    #[validate(length(min = 3, max = 50))]
    pub slug: String,
    #[validate(length(max = 140))]
    pub tagline: Option<String>,
    #[validate(length(max = 2000))]
    pub description: Option<String>,
    pub division: String,
    #[validate(length(min = 5, max = 300))]
    pub pickup_address: String,
    pub contact_phone: String,
}

#[derive(Debug, Deserialize, Validate)]
pub struct UpdateVendorRequest {
    #[validate(length(min = 2, max = 100))]
    pub name: Option<String>,
    #[validate(length(max = 140))]
    pub tagline: Option<String>,
    #[validate(length(max = 2000))]
    pub description: Option<String>,
    #[validate(length(min = 5, max = 300))]
    pub pickup_address: Option<String>,
    pub contact_phone: Option<String>,
    pub agent_visible: Option<bool>,
}

#[derive(Debug, Serialize)]
pub struct VendorDto {
    pub id: Uuid,
    pub slug: String,
    pub name: String,
    pub status: String,
    pub division: String,
    pub tagline: Option<String>,
    pub description: Option<String>,
    pub pickup_address: String,
    pub commission_bps: i32,
    pub agent_visible: bool,
}

#[derive(Debug, Serialize)]
pub struct VendorDashboardDto {
    pub vendor_id: Uuid,
    pub name: String,
    pub status: String,
    pub active_products: i64,
    pub orders_to_fulfil: i64,
    pub orders_in_transit: i64,
    pub low_stock_variants: i64,
    pub payable_balance_ugx: i64,
}

#[derive(Debug, Deserialize, Validate)]
pub struct UpsertProductRequest {
    pub category_id: Uuid,
    #[validate(length(min = 2, max = 140))]
    pub name: String,
    #[validate(length(min = 3, max = 60))]
    pub slug: String,
    #[validate(length(max = 80))]
    pub brand: Option<String>,
    #[validate(length(max = 5000))]
    pub description: Option<String>,
    #[validate(length(max = 3000))]
    pub ingredients: Option<String>,
    #[validate(length(max = 2000))]
    pub usage_notes: Option<String>,
    #[serde(default)]
    pub attributes: serde_json::Value,
    #[serde(default = "default_true")]
    pub agent_visible: bool,
}

fn default_true() -> bool {
    true
}

#[derive(Debug, Deserialize, Validate)]
pub struct UpsertVariantRequest {
    #[validate(length(min = 1, max = 64))]
    pub sku: String,
    #[validate(length(min = 1, max = 80))]
    pub label: String,
    #[validate(range(min = 100, max = 50_000_000))]
    pub price_ugx: i64,
    pub compare_at_ugx: Option<i64>,
    #[validate(range(min = 0, max = 1_000_000))]
    pub stock_qty: i32,
    #[validate(range(min = 0, max = 10_000))]
    pub low_stock_threshold: i32,
    pub weight_grams: Option<i32>,
    pub barcode: Option<String>,
    pub expiry_date: Option<chrono::NaiveDate>,
    #[validate(length(max = 64))]
    pub batch_number: Option<String>,
    #[serde(default = "default_true")]
    pub is_active: bool,
}

#[derive(Debug, Deserialize, Validate)]
pub struct RegisterImageRequest {
    #[validate(length(min = 10, max = 400))]
    pub object_key: String,
    #[validate(length(min = 1, max = 200))]
    pub alt_text: String,
    #[validate(range(min = 1, max = 4000))]
    pub width_px: i32,
    #[validate(range(min = 1, max = 4000))]
    pub height_px: i32,
    #[validate(range(min = 1, max = 2_097_152))]
    pub bytes: i32,
    #[serde(default)]
    pub sort_order: i32,
}

#[derive(Debug, Deserialize, Validate)]
pub struct PublishProductRequest {
    pub status: String,
}

#[derive(Debug, Deserialize, Validate)]
pub struct AdjustStockRequest {
    #[validate(range(min = -100_000, max = 100_000))]
    pub delta: i32,
    pub reason: String,
    #[validate(length(max = 300))]
    pub note: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct ProductAdminDto {
    pub id: Uuid,
    pub slug: String,
    pub name: String,
    pub status: String,
    pub category_id: Uuid,
    pub agent_visible: bool,
    pub updated_at: chrono::DateTime<chrono::Utc>,
}

#[derive(Debug, Serialize)]
pub struct VariantAdminDto {
    pub id: Uuid,
    pub sku: String,
    pub label: String,
    pub price_ugx: i64,
    pub stock_qty: i32,
    pub reserved_qty: i32,
    pub is_active: bool,
}

#[derive(Debug, Deserialize, Validate)]
pub struct VendorOrderStatusRequest {
    pub status: String,
    pub expected_version: i32,
    #[validate(length(max = 300))]
    pub reason: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct VendorOrderDto {
    pub id: Uuid,
    pub order_number: String,
    pub status: String,
    pub payment_method: String,
    pub total_ugx: i64,
    pub vendor_net_ugx: i64,
    pub placed_at: chrono::DateTime<chrono::Utc>,
    pub version: i32,
    pub discreet_packaging: bool,
}

#[derive(Debug, Deserialize, Validate)]
pub struct PayoutDestinationRequest {
    pub phone: String,
    pub network: String,
}


#[derive(Debug, Serialize, sqlx::FromRow)]
pub struct VendorProductListItemDto {
    pub id: Uuid,
    pub slug: String,
    pub name: String,
    pub status: String,
    pub category_id: Uuid,
    pub brand: Option<String>,
    pub variant_count: i64,
    pub available_stock: i64,
    pub min_price_ugx: Option<i64>,
    pub variants: serde_json::Value,
    pub updated_at: chrono::DateTime<chrono::Utc>,
}
