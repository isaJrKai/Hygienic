use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;
use validator::Validate;

#[derive(Debug, Deserialize, Serialize, Validate)]
pub struct CreateServiceProviderRequest {
    #[validate(length(min = 3, max = 50))]
    pub slug: String,
    pub provider_kind: String,
    #[validate(length(min = 2, max = 120))]
    pub display_name: String,
    #[validate(length(max = 240))]
    pub summary: Option<String>,
    #[validate(length(max = 4000))]
    pub description: Option<String>,
    pub public_phone_e164: Option<String>,
    #[validate(email)]
    pub public_email: Option<String>,
}

#[derive(Debug, Deserialize, Validate)]
pub struct UpdateServiceProviderRequest {
    #[validate(length(min = 2, max = 120))]
    pub display_name: Option<String>,
    #[validate(length(max = 240))]
    pub summary: Option<String>,
    #[validate(length(max = 4000))]
    pub description: Option<String>,
    pub public_phone_e164: Option<String>,
    #[validate(email)]
    pub public_email: Option<String>,
}

#[derive(Debug, Deserialize, Serialize, Validate)]
pub struct CreateServiceProviderLocationRequest {
    #[validate(length(min = 3, max = 50))]
    pub slug: String,
    #[validate(length(min = 2, max = 100))]
    pub name: String,
    #[validate(length(min = 3, max = 300))]
    pub address_line: String,
    #[validate(length(max = 100))]
    pub area: Option<String>,
    #[validate(length(max = 100))]
    pub district: Option<String>,
    #[validate(length(max = 100))]
    pub region: Option<String>,
    #[validate(length(min = 2, max = 2))]
    pub country_code: Option<String>,
    pub latitude: Option<f64>,
    pub longitude: Option<f64>,
    pub public_phone_e164: Option<String>,
    #[validate(length(min = 1, max = 80))]
    pub timezone: Option<String>,
    #[serde(default)]
    pub is_primary: bool,
}

#[derive(Debug, Deserialize, Serialize, Validate)]
pub struct CreateServiceOfferingRequest {
    #[validate(length(min = 3, max = 60))]
    pub slug: String,
    #[validate(length(min = 2, max = 140))]
    pub title: String,
    pub offering_kind: String,
    #[validate(length(max = 240))]
    pub summary: Option<String>,
    #[validate(length(max = 4000))]
    pub description: Option<String>,
    pub delivery_mode: String,
    pub duration_minutes: i32,
    pub price_ugx: i64,
    pub is_free: bool,
    #[serde(default = "default_true")]
    pub requires_booking: bool,
    #[serde(default)]
    pub booking_confirmation_mode: Option<String>,
    pub capacity: Option<i32>,
    pub location_id: Option<Uuid>,
}

fn default_true() -> bool {
    true
}

#[derive(Debug, Deserialize, Validate)]
pub struct UpdateServiceOfferingRequest {
    #[validate(length(min = 2, max = 140))]
    pub title: Option<String>,
    #[validate(length(max = 240))]
    pub summary: Option<String>,
    #[validate(length(max = 4000))]
    pub description: Option<String>,
    pub delivery_mode: Option<String>,
    pub duration_minutes: Option<i32>,
    pub price_ugx: Option<i64>,
    pub is_free: Option<bool>,
    pub requires_booking: Option<bool>,
    pub booking_confirmation_mode: Option<String>,
    pub capacity: Option<i32>,
    pub location_id: Option<Uuid>,
    pub publication_status: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize, FromRow)]
pub struct ServiceProviderDto {
    pub id: Uuid,
    pub slug: String,
    pub provider_kind: String,
    pub display_name: String,
    pub summary: Option<String>,
    pub description: Option<String>,
    pub status: String,
    pub public_phone_e164: Option<String>,
    pub public_email: Option<String>,
    pub created_at: chrono::DateTime<chrono::Utc>,
}

#[derive(Debug, Serialize, FromRow)]
pub struct MyServiceProviderDto {
    pub id: Uuid,
    pub slug: String,
    pub provider_kind: String,
    pub display_name: String,
    pub summary: Option<String>,
    pub status: String,
    pub member_role: String,
    pub created_at: chrono::DateTime<chrono::Utc>,
}

#[derive(Debug, Deserialize, Serialize, FromRow)]
pub struct ServiceProviderLocationDto {
    pub id: Uuid,
    pub provider_id: Uuid,
    pub slug: String,
    pub name: String,
    pub address_line: String,
    pub area: Option<String>,
    pub district: Option<String>,
    pub region: Option<String>,
    pub country_code: String,
    pub latitude: Option<f64>,
    pub longitude: Option<f64>,
    pub public_phone_e164: Option<String>,
    pub timezone: String,
    pub is_primary: bool,
}

#[derive(Debug, Deserialize, Serialize, FromRow)]
pub struct ServiceOfferingDto {
    pub id: Uuid,
    pub provider_id: Uuid,
    pub location_id: Option<Uuid>,
    pub slug: String,
    pub title: String,
    pub offering_kind: String,
    pub summary: Option<String>,
    pub description: Option<String>,
    pub delivery_mode: String,
    pub duration_minutes: i32,
    pub price_ugx: i64,
    pub is_free: bool,
    pub requires_booking: bool,
    pub booking_confirmation_mode: String,
    pub capacity: Option<i32>,
    pub publication_status: String,
    pub published_at: Option<chrono::DateTime<chrono::Utc>>,
}

#[derive(Debug, Deserialize, Serialize, Validate)]
pub struct CreateServiceProviderWorkspaceRequest {
    #[validate(nested)]
    pub provider: CreateServiceProviderRequest,
    #[validate(nested)]
    pub location: CreateServiceProviderLocationRequest,
    #[validate(nested)]
    pub offering: CreateServiceOfferingRequest,
    pub availability: Vec<crate::appointments::dto::AvailabilityRuleInput>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct ServiceProviderProfileDto {
    pub provider: ServiceProviderDto,
    pub locations: Vec<ServiceProviderLocationDto>,
    pub offerings: Vec<ServiceOfferingDto>,
}


#[derive(Debug, Deserialize)]
pub struct ServiceOfferingSearchQuery {
    pub q: Option<String>,
    pub area: Option<String>,
    pub limit: Option<i64>,
    pub offset: Option<i64>,
}

#[derive(Debug, Serialize, FromRow)]
pub struct PublicServiceOfferingDto {
    pub id: Uuid,
    pub provider_id: Uuid,
    pub provider_slug: String,
    pub provider_name: String,
    pub provider_kind: String,
    pub offering_slug: String,
    pub title: String,
    pub offering_kind: String,
    pub summary: Option<String>,
    pub description: Option<String>,
    pub delivery_mode: String,
    pub duration_minutes: i32,
    pub price_ugx: i64,
    pub is_free: bool,
    pub requires_booking: bool,
    pub booking_confirmation_mode: String,
    pub location_id: Uuid,
    pub location_name: String,
    pub address_line: String,
    pub area: Option<String>,
    pub district: String,
    pub timezone: String,
}
