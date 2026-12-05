use serde::{Deserialize, Serialize};
use uuid::Uuid;
use validator::Validate;

#[derive(Debug, Deserialize, Validate)]
pub struct ApplyAsSpecialistRequest {
    #[validate(length(min = 2, max = 100))]
    pub display_name: String,
    #[validate(length(min = 3, max = 50))]
    pub slug: String,
    pub specialist_type: String,
    #[validate(length(max = 160))]
    pub headline: Option<String>,
    #[validate(length(max = 3000))]
    pub bio: Option<String>,
    pub languages: Vec<String>,
    pub consult_modes: Vec<String>,
    pub register_name: Option<String>,
    pub register_number: Option<String>,
    pub register_expires_on: Option<chrono::NaiveDate>,
    pub licence_doc_key: Option<String>,
    pub id_doc_key: Option<String>,
    pub indemnity_doc_key: Option<String>,
}

#[derive(Debug, Deserialize, Validate)]
pub struct UpdateSpecialistRequest {
    #[validate(length(min = 2, max = 100))]
    pub display_name: Option<String>,
    #[validate(length(max = 160))]
    pub headline: Option<String>,
    #[validate(length(max = 3000))]
    pub bio: Option<String>,
    pub languages: Option<Vec<String>>,
    pub consult_modes: Option<Vec<String>>,
    #[validate(length(max = 300))]
    pub in_person_address: Option<String>,
    pub agent_visible: Option<bool>,
}

#[derive(Debug, Serialize)]
pub struct SpecialistDto {
    pub id: Uuid,
    pub slug: String,
    pub display_name: String,
    pub specialist_type: String,
    pub scope_flag: String,
    pub status: String,
    pub headline: Option<String>,
    pub bio: Option<String>,
    pub languages: Vec<String>,
    pub commission_bps: i32,
}

#[derive(Debug, Serialize)]
pub struct SpecialistDashboardDto {
    pub specialist_id: Uuid,
    pub display_name: String,
    pub status: String,
    pub upcoming_bookings: i64,
    pub active_consultations: i64,
    pub completed_consultations: i64,
    pub average_rating: f64,
    pub payable_balance_ugx: i64,
}

#[derive(Debug, Deserialize, Validate)]
pub struct UpsertServiceRequest {
    #[validate(length(min = 2, max = 120))]
    pub title: String,
    pub mode: String,
    #[validate(range(min = 10, max = 120))]
    pub duration_min: i32,
    #[validate(range(min = 0, max = 50_000_000))]
    pub price_ugx: i64,
    #[serde(default)]
    pub is_free: bool,
    #[validate(length(max = 2000))]
    pub description: Option<String>,
    #[serde(default = "default_true")]
    pub is_active: bool,
}

fn default_true() -> bool {
    true
}

#[derive(Debug, Serialize)]
pub struct ServiceDto {
    pub id: Uuid,
    pub title: String,
    pub mode: String,
    pub duration_min: i32,
    pub price_ugx: i64,
    pub is_free: bool,
    pub description: Option<String>,
    pub is_active: bool,
}

#[derive(Debug, Deserialize, Validate)]
pub struct AvailabilityRuleRequest {
    #[validate(range(min = 0, max = 6))]
    pub weekday: i16,
    #[validate(range(min = 0, max = 1439))]
    pub start_minute: i16,
    #[validate(range(min = 1, max = 1440))]
    pub end_minute: i16,
}

#[derive(Debug, Deserialize, Validate)]
pub struct AvailabilityExceptionRequest {
    pub on_date: chrono::NaiveDate,
    pub is_available: bool,
    pub start_minute: Option<i16>,
    pub end_minute: Option<i16>,
    #[validate(length(max = 200))]
    pub reason: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct AvailabilityRuleDto {
    pub id: Uuid,
    pub weekday: i16,
    pub start_minute: i16,
    pub end_minute: i16,
}

#[derive(Debug, Deserialize, Validate)]
pub struct CompleteConsultRequest {
    #[validate(length(min = 10, max = 5000))]
    pub summary: String,
    #[validate(length(max = 5000))]
    pub self_care_plan: Option<String>,
    #[validate(length(max = 300))]
    pub referral_note: Option<String>,
    #[serde(default)]
    pub escalated: bool,
    #[serde(default)]
    pub product_suggestions: Vec<Uuid>,
}

#[derive(Debug, Serialize)]
pub struct SpecialistBookingDto {
    pub id: Uuid,
    pub booking_number: String,
    pub status: String,
    pub mode: String,
    pub scheduled_start: Option<chrono::DateTime<chrono::Utc>>,
    pub scheduled_end: Option<chrono::DateTime<chrono::Utc>>,
    pub price_ugx: i64,
    pub specialist_net_ugx: i64,
    pub sensitivity: String,
    pub version: i32,
}
