use axum::{extract::State, http::StatusCode, Json};
use serde::Serialize;
use crate::{app::AppState, error::ApiError};

#[derive(Serialize)]
pub struct HealthResponse { pub status: &'static str }

pub async fn healthz() -> Json<HealthResponse> {
    Json(HealthResponse { status: "ok" })
}

pub async fn readyz(State(state): State<AppState>) -> Result<(StatusCode, Json<HealthResponse>), ApiError> {
    sqlx::query("SELECT 1").execute(&state.pool).await?;
    Ok((StatusCode::OK, Json(HealthResponse { status: "ready" })))
}
