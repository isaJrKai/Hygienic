use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

#[derive(Debug, Deserialize)]
pub struct SlotQuery {
    pub from: NaiveDate,
    pub to: NaiveDate,
}

#[derive(Debug, Serialize, FromRow)]
pub struct SlotDto {
    pub slot_start: DateTime<Utc>,
    pub slot_end: DateTime<Utc>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct AvailabilityRuleInput {
    pub weekday: i16,
    pub start_minute: i16,
    pub end_minute: i16,
    pub slot_interval_minutes: Option<i16>,
}

#[derive(Debug, Deserialize)]
pub struct ReplaceAvailabilityRequest {
    pub member_user_id: Option<Uuid>,
    pub rules: Vec<AvailabilityRuleInput>,
}

#[derive(Debug, Serialize, FromRow)]
pub struct AvailabilityRuleDto {
    pub id: Uuid,
    pub offering_id: Uuid,
    pub member_user_id: Uuid,
    pub weekday: i16,
    pub start_minute: i16,
    pub end_minute: i16,
    pub slot_interval_minutes: i16,
}

#[derive(Debug, Deserialize)]
pub struct CreateAvailabilityExceptionRequest {
    pub member_user_id: Option<Uuid>,
    pub on_date: NaiveDate,
    pub is_available: bool,
    pub start_minute: Option<i16>,
    pub end_minute: Option<i16>,
    pub slot_interval_minutes: Option<i16>,
    pub reason: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct CreatedAvailabilityExceptionDto {
    pub id: Uuid,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct CreateAppointmentRequest {
    pub offering_id: Uuid,
    pub scheduled_start: DateTime<Utc>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct RescheduleAppointmentRequest {
    pub scheduled_start: DateTime<Utc>,
    pub expected_version: i32,
}

#[derive(Debug, Deserialize)]
pub struct AppointmentStatusRequest {
    pub status: String,
    pub expected_version: i32,
    pub cancel_reason_code: Option<String>,
}

#[derive(Debug, Serialize, Deserialize, FromRow)]
pub struct CreatedAppointmentDto {
    pub reservation_id: Uuid,
    pub booking_number: String,
    pub status: String,
    pub scheduled_start: DateTime<Utc>,
    pub scheduled_end: DateTime<Utc>,
    pub price_ugx: i64,
    pub is_free: bool,
    pub offering_title: String,
}

#[derive(Debug, Serialize, FromRow)]
pub struct ServiceAppointmentDto {
    pub id: Uuid,
    pub booking_number: String,
    pub provider_id: Uuid,
    pub provider_name: String,
    pub offering_id: Uuid,
    pub offering_title: String,
    pub location_id: Uuid,
    pub location_name: String,
    pub address_line: String,
    pub area: Option<String>,
    pub scheduled_start: DateTime<Utc>,
    pub scheduled_end: DateTime<Utc>,
    pub status: String,
    pub price_ugx: i64,
    pub is_free: bool,
    pub version: i32,
    pub customer_display_name: Option<String>,
}
