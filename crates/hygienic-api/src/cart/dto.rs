use serde::{Deserialize, Serialize};
use uuid::Uuid;
use validator::Validate;

#[derive(Debug, Deserialize, Validate)]
pub struct UpsertCartItemRequest {
    pub variant_id: Uuid,
    #[validate(range(min = 1, max = 50))]
    pub qty: i32,
}
#[derive(Debug, Deserialize, Validate)]
pub struct UpsertCartItemByPathRequest {
    #[validate(range(min = 1, max = 50))]
    pub qty: i32,
}
#[derive(Debug, Serialize)]
pub struct CartItemDto {
    pub variant_id: Uuid,
    pub product_id: Uuid,
    pub vendor_id: Uuid,
    pub product_name: String,
    pub variant_label: String,
    pub price_ugx: i64,
    pub qty: i32,
    pub line_total_ugx: i64,
    pub available_qty: i32,
    pub image_key: Option<String>,
}
#[derive(Debug, Serialize)]
pub struct CartDto {
    pub cart_id: Uuid,
    pub items: Vec<CartItemDto>,
    pub subtotal_ugx: i64,
}
