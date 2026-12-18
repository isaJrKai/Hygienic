use serde::{Deserialize, Serialize};
use uuid::Uuid;
use validator::Validate;

#[derive(Debug, Deserialize)]
pub struct SpecialistSearch {
    pub specialist_type: Option<String>,
    pub mode: Option<String>,
    #[serde(default = "default_limit")]
    pub limit: i64,
    #[serde(default)]
    pub offset: i64,
}

fn default_limit() -> i64 {
    20
}

#[derive(Debug, Serialize)]
pub struct PublicSpecialistDto {
    pub id: Uuid,
    pub slug: String,
    pub display_name: String,
    pub specialist_type: String,
    pub scope_flag: String,
    pub headline: Option<String>,
    pub languages: Vec<String>,
    pub average_rating: f64,
}

#[derive(Debug, Deserialize)]
pub struct SlotQuery {
    pub service_id: Uuid,
    pub from: chrono::NaiveDate,
    pub to: chrono::NaiveDate,
    pub category_id: Option<Uuid>,
}

#[derive(Debug, Serialize, sqlx::FromRow)]
pub struct SpecialistCategoryDto {
    pub id: Uuid,
    pub slug: String,
    pub name: String,
    pub sensitivity: String,
    pub age_scope: String,
}

#[derive(Debug, Serialize)]
pub struct SlotDto {
    pub slot_start: chrono::DateTime<chrono::Utc>,
    pub slot_end: chrono::DateTime<chrono::Utc>,
}

#[derive(Debug, Deserialize, Serialize, Validate)]
pub struct CreateBookingRequest {
    pub specialist_id: Uuid,
    pub service_id: Uuid,
    pub category_id: Option<Uuid>,
    pub scheduled_start: chrono::DateTime<chrono::Utc>,
    pub payment_method: String,
    #[validate(length(min = 5, max = 3000))]
    pub reason: String,
    #[serde(default)]
    pub age_confirmed: bool,
    pub guardian_user_id: Option<Uuid>,
    pub payer_phone: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct BookingCreatedDto {
    pub booking_id: Uuid,
    pub booking_number: String,
    pub status: String,
    pub scheduled_start: chrono::DateTime<chrono::Utc>,
    pub scheduled_end: chrono::DateTime<chrono::Utc>,
    pub price_ugx: i64,
    pub payment_id: Option<Uuid>,
}

#[derive(Debug, Deserialize, Validate)]
pub struct SendMessageRequest {
    #[validate(length(min = 1, max = 5000))]
    pub body: String,
    #[validate(length(max = 400))]
    pub attachment_key: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct MessageDto {
    pub id: Uuid,
    pub sender_role: String,
    pub body: String,
    pub attachment_key: Option<String>,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub read_at: Option<chrono::DateTime<chrono::Utc>>,
}

#[derive(Debug, Serialize)]
pub struct BookingDto {
    pub id: Uuid,
    pub booking_number: String,
    pub specialist_id: Uuid,
    pub specialist_name: String,
    pub service_title: String,
    pub mode: String,
    pub status: String,
    pub scheduled_start: Option<chrono::DateTime<chrono::Utc>>,
    pub scheduled_end: Option<chrono::DateTime<chrono::Utc>>,
    pub price_ugx: i64,
    pub version: i32,
}

#[derive(Debug, Deserialize, Validate)]
pub struct BookingStatusRequest {
    pub status: String,
    pub expected_version: i32,
    #[validate(length(max = 300))]
    pub reason: Option<String>,
}

#[derive(Debug, Deserialize, Validate)]
pub struct ConsultReviewRequest {
    #[validate(range(min = 1, max = 5))]
    pub rating: i16,
    #[validate(length(max = 1000))]
    pub body: Option<String>,
}

#[derive(Debug, Serialize, sqlx::FromRow)]
pub struct PublicServiceDto {
    pub id: Uuid,
    pub title: String,
    pub mode: String,
    pub duration_min: i32,
    pub price_ugx: i64,
    pub is_free: bool,
    pub description: Option<String>,
}
