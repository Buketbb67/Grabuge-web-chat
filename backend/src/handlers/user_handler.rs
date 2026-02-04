use axum::{
    extract::{Json, State, Path},
    http::StatusCode,
    response::IntoResponse,
    Extension,
};
use serde::{Deserialize, Serialize};
use sqlx::MySqlPool;
use crate::services::user_service;
use crate::errors::ServiceError;

#[derive(Deserialize)]
pub struct UpdateRolePayload {
    pub role: String,
}

#[derive(Serialize)]
pub struct UserDetailsResponse {
    pub username: String,
    pub email: String,
    pub statut: String,
    pub servers: Vec<(i32, String)>,
}

pub async fn get_user_info(
    State(pool): State<MySqlPool>,
    Extension(user_id): Extension<i32>,
) -> impl IntoResponse {
    match user_service::get_user_info(&pool, user_id).await {
        Ok(user) => {
            let response = UserDetailsResponse {
                username: user.username,
                email: user.email,
                statut: user.status,
                servers: user.servers,
            };
            (StatusCode::OK, Json(response)).into_response()
        }
        Err(_) => (StatusCode::NOT_FOUND, "User not found").into_response(),
    }
}

pub async fn update_member_role(
    State(pool): State<MySqlPool>,
    Extension(actor_id): Extension<i32>,
    Path((server_id, user_id)): Path<(i32, i32)>,
    Json(payload): Json<UpdateRolePayload>,
) -> impl IntoResponse {
    match user_service::change_user_role(&pool, actor_id, user_id, server_id, &payload.role).await {
        Ok(_) => StatusCode::OK.into_response(),
        Err(ServiceError::NotOwner) => (StatusCode::FORBIDDEN, "Not authorized").into_response(),
        _ => (StatusCode::INTERNAL_SERVER_ERROR, "Failed to update role").into_response(),
    }
}