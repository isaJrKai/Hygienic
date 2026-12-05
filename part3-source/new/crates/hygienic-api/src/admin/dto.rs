use serde::Deserialize;
use validator::Validate;

#[derive(Debug, Deserialize, Validate)]
pub struct ModerationRequest {
    pub decision: String,
    #[validate(length(min = 5, max = 1000))]
    pub note: String,
}

#[derive(Debug, Deserialize, Validate)]
pub struct SensitiveAccessRequest {
    #[validate(length(min = 10, max = 500))]
    pub reason: String,
}

#[derive(Debug, Deserialize, Validate)]
pub struct PayoutDecisionRequest {
    pub decision: String,
    #[validate(length(min = 5, max = 500))]
    pub note: String,
}
