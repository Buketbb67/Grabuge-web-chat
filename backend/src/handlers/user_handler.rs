use axum::{
    extract::{Json, State, Path},
    http::StatusCode,
    response::IntoResponse,
    Extension,
};
use serde::{Deserialize, Serialize};
use sqlx::MySqlPool;
use crate::db::user as db_user;

#[derive(Serialize)]
pub struct UserDetailsResponse {
    pub username: String,
    pub email: String,
    pub statut: String,
}

// #[derive(Deserialize)]
// pub struct UpdateStatusPayload {
//     pub statut: String,
// }

#[derive(Deserialize)]
pub struct UpdateRolePayload {
    pub role: String,
}

pub async fn get_user_info(
    State(pool): State<MySqlPool>,
    Extension(user_id): Extension<i32>,
) -> impl IntoResponse {
    match db_user::get_user_by_id(&pool, user_id).await {
        Ok(user) => {
            let response = UserDetailsResponse {
                username: user.username,
                email: user.email,
                statut: user.statut.unwrap_or_else(|| "offline".to_string()),
            };
            (StatusCode::OK, Json(response)).into_response()
        }
        Err(_) => (StatusCode::NOT_FOUND, "User not found").into_response(),
    }
}

// pub async fn update_status(
//     State(pool): State<MySqlPool>,
//     Extension(user_id): Extension<i32>,
//     Json(payload): Json<UpdateStatusPayload>,
// ) -> impl IntoResponse {
//     match db_user::update_user_status(&pool, user_id, &payload.statut).await {
//         Ok(rows) if rows > 0 => StatusCode::OK.into_response(),
//         _ => (StatusCode::INTERNAL_SERVER_ERROR, "Failed to update status").into_response(),
//     }
// }

pub async fn update_member_role(
    State(pool): State<MySqlPool>,
    Path((server_id, user_id)): Path<(i32, i32)>,
    Json(payload): Json<UpdateRolePayload>,
) -> impl IntoResponse {
    match db_user::update_member_role_in_db(&pool, server_id, user_id, &payload.role).await {
        Ok(rows) if rows > 0 => StatusCode::OK.into_response(),
        _ => (StatusCode::NOT_FOUND, "Member or server not found").into_response(),
    }
}