use axum::{
    extract::{Json, State, Path},
    http::StatusCode,
    response::IntoResponse,
    //Extension,
};
use serde::{Deserialize, Serialize};
use sqlx::MySqlPool;

#[derive(Serialize)]
pub struct UserDetailsResponse {
    pub username: String,
    pub email: String,
    pub statut: String
}

#[derive(Serialize, sqlx::FromRow)]
// pub struct UserInfo {
//     pub id_user: i32,
//     pub username: String,
//     pub email: String,
//     pub statut: String,
// }

// #[derive(Deserialize)]
// pub struct UpdateStatus {
//     pub statut: String,
// }

// #[derive(Deserialize)]
// pub struct UpdateRole {
//     pub server_id: i32,
//     pub user_id: i32,
//     pub role: String,
// }

// pub async fn update_status(
//     State(pool): State<MySqlPool>,
//     Extension(user_id): Extension<i32>, // Sécurité : récupéré du JWT
//     Json(payload): Json<UpdateStatus>,
// ) -> impl IntoResponse {
//     let result = sqlx::query!(
//         "UPDATE users SET statut = ? WHERE ID_users = ?",
//         payload.statut,
//         user_id
//     )
//     .execute(&pool)
//     .await;

//     match result {
//         Ok(_) => StatusCode::OK.into_response(),
//         Err(_) => (StatusCode::INTERNAL_SERVER_ERROR, "Failed to update status").into_response(),
//     }
// }

#[derive(Deserialize)]
pub struct UpdateRolePayload {
    pub role: String,
}

pub async fn update_member_role(
    State(pool): State<MySqlPool>,
    Path((server_id, user_id)): Path<(i32, i32)>,
    Json(payload): Json<UpdateRolePayload>,
) -> impl IntoResponse {
    let result = sqlx::query!(
        "UPDATE list_user_and_server SET role = ? WHERE ID_server = ? AND ID_user = ?",
        payload.role,
        server_id,
        user_id
    )
    .execute(&pool)
    .await;

    match result {
        Ok(res) if res.rows_affected() > 0 => StatusCode::OK.into_response(),
        _ => (StatusCode::NOT_FOUND, "Member or server not found").into_response(),
    }
}

pub async fn get_user_info(
    State(pool): State<MySqlPool>,
    axum::Extension(user_id): axum::Extension<i32>,
) -> impl IntoResponse {

    let result = sqlx::query!(
    "SELECT username as `username!`, email as `email!`, statut as `statut` 
     FROM users WHERE ID_users = ?",
    user_id
)
    .fetch_one(&pool)
    .await
    .unwrap();

// Ici, plus besoin de unwrap, ce sont déjà des String
let response = UserDetailsResponse {
    username: result.username,
    email: result.email,
    statut: result.statut.unwrap_or_else(|| "offline".to_string()),
};

    (StatusCode::OK, Json(response)).into_response()
}