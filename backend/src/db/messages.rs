use axum::{
    extract::{Json, State, Path},
    http::StatusCode,
    response::IntoResponse,
    Extension,
};
use serde::{Deserialize, Serialize};
use sqlx::MySqlPool;
use chrono::NaiveDateTime;

#[derive(Deserialize)]
pub struct CreateMessage {
    pub channel_id: i32,
    pub message: String,
}

#[derive(Serialize, sqlx::FromRow)]
pub struct MessageInfo {
    pub id_message: i32,
    pub id_expeditor: i32,
    pub send_date: NaiveDateTime,
    pub message: String,
}

pub async fn send_message(
    State(pool): State<MySqlPool>,
    Extension(user_id): Extension<i32>, // Récupéré via JWT
    Json(payload): Json<CreateMessage>,
) -> impl IntoResponse {
    let result = sqlx::query!(
        "INSERT INTO messages (ID_channel, ID_expeditor, message) VALUES (?, ?, ?)",
        payload.channel_id,
        user_id,
        payload.message
    )
    .execute(&pool)
    .await;

    match result {
        Ok(res) => (StatusCode::CREATED, Json(res.last_insert_id())).into_response(),
        Err(e) => {
            eprintln!("DB Error: {}", e);
            (StatusCode::INTERNAL_SERVER_ERROR, "Failed to send message").into_response()
        }
    }
}

pub async fn delete_message(
    State(pool): State<MySqlPool>,
    Extension(user_id): Extension<i32>, // Sécurité : seul l'auteur peut supprimer
    Path(message_id): Path<i32>,
) -> impl IntoResponse {
    let result = sqlx::query!(
        "DELETE FROM messages WHERE id = ? AND ID_expeditor = ?",
        message_id,
        user_id
    )
    .execute(&pool)
    .await;

    match result {
        Ok(res) if res.rows_affected() > 0 => StatusCode::OK.into_response(),
        _ => (StatusCode::NOT_FOUND, "Message not found or unauthorized").into_response(),
    }
}

pub async fn get_channel_messages(
    State(pool): State<MySqlPool>,
    Path(channel_id): Path<i32>,
) -> impl IntoResponse {
    let result = sqlx::query_as!(
        MessageInfo,
        "SELECT id as `id_message!`, ID_expeditor as `id_expeditor!`, send_date as `send_date!`, message as `message!`
         FROM messages 
         WHERE ID_channel = ? 
         ORDER BY send_date DESC 
         LIMIT 50",
        channel_id
    )
    .fetch_all(&pool)
    .await;

    match result {
        Ok(messages) => (StatusCode::OK, Json(messages)).into_response(),
        Err(e) => {
            eprintln!("DB Error: {}", e);
            StatusCode::INTERNAL_SERVER_ERROR.into_response()
        }
    }
}