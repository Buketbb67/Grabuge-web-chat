use sqlx::{MySqlPool, FromRow};
use chrono::NaiveDateTime;
use axum::{
    extract::State,
    response::Json,
    http::StatusCode,
};
use serde::Serialize;

#[derive(Debug, Clone, FromRow, Serialize)]
pub struct UserInfo {
    id_user: i64,
    username: String,
    email: String,
    statut: String,
}

pub async fn change_user_status_db(
    pool: &MySqlPool,
    statut: &str,
    user_id: i32, 
) -> Result<(), String> {
    sqlx::query!(
        "UPDATE users SET statut = ? WHERE ID_users = ?",
        statut,
        user_id,  
    )
    .execute(pool)
    .await
    .map_err(|_| "Database error")?;

   Ok(())
}

pub async fn change_role_user_db(
    pool: &MySqlPool,
    user_role: &str,
    user_id: i32,
    server_id: i32,
) -> Result<(), String> {
    let result = sqlx::query!(
        "UPDATE list_user_and_server SET role = ? WHERE ID_user = ? AND ID_server = ?",
        user_role,
        user_id,
        server_id,
    ) 
    .execute(pool)
    .await
    .map_err(|_| "Database error")?;

    if result.rows_affected() == 0 {
        return Err("User not found or not authorized".into());
    }

    Ok(())
}

pub async fn retrieve_user(
    State(pool): State<MySqlPool>,
    id_user: i64
) -> Result<Json<UserInfo>, StatusCode> {
    let user_data = sqlx::query_as!(
    UserInfo,
    "SELECT ID_users as `id_user!`, username as `username!`, email as `email!`, statut as `statut!`
     FROM users 
     WHERE ID_users = ?",
    id_user
    )
    .fetch_one(&pool)
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    
    Ok(Json(user_data))
}