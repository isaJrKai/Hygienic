use serde::{Deserialize, Serialize};
use uuid::Uuid;
use validator::Validate;

#[derive(Debug, Deserialize, Validate)]
pub struct CreateAddressRequest {
    pub zone_id: Uuid,
    #[validate(length(min = 1, max = 40))]
    pub label: String,
    #[validate(length(min = 1, max = 80))]
    pub recipient_name: String,
    #[validate(length(min = 7, max = 24))]
    pub phone: String,
    #[validate(length(min = 3, max = 300))]
    pub landmark: String,
    #[validate(length(max = 300))]
    pub street_detail: Option<String>,
}

#[derive(Debug, Serialize, sqlx::FromRow)]
pub struct DeliveryZoneDto {
    pub id: Uuid,
    pub name: String,
    pub division: String,
    pub fee_ugx: i64,
    pub cod_allowed: bool,
}

#[derive(Debug, Serialize, sqlx::FromRow)]
pub struct AddressDto {
    pub id: Uuid,
    pub zone_id: Uuid,
    pub label: String,
    pub recipient_name: String,
    pub recipient_phone_e164: String,
    pub landmark: String,
    pub street_detail: Option<String>,
    pub is_default: bool,
    pub zone_name: String,
    pub division: String,
    pub fee_ugx: i64,
    pub cod_allowed: bool,
}
