use axum::{extract::{Json, State, Path}, http::StatusCode, response::IntoResponse, Extension};
use serde::Serialize;
use sqlx::MySqlPool;
use crate::services::invite_service;
use crate::errors::ServiceError;

#[derive(Serialize)]
pub struct CreateInvite {
    pub code: String,
    pub expires_at: String
}

pub async fn create_invite_code(
    State(pool): State<MySqlPool>,
    Extension(user_id): Extension<i32>,
    Path(server_id): Path<i32>
) -> impl IntoResponse {
    match invite_service::create_invite_code(&pool, user_id, server_id).await {
        Ok(generated_code) => (
            StatusCode::CREATED, 
            Json(CreateInvite {
                code: generated_code,
                expires_at: "10 minutes".to_string()
            })
        ).into_response(),
        Err(ServiceError::Unauthorized) => StatusCode::FORBIDDEN.into_response(),
        Err(ServiceError::ServerNotFound) => StatusCode::NOT_FOUND.into_response(),
        Err(_) => StatusCode::INTERNAL_SERVER_ERROR.into_response(),
    }
}