use sqlx::{MySqlPool, FromRow};
use chrono::NaiveDateTime;
use axum::{
    extract::State,
    response::Json,
    http::StatusCode,
};
use serde::Serialize;

#[derive(Debug, Clone, FromRow, Serialize)]
pub struct MessageInfo {
    id_message: i64,
    id_expeditor: i64,
    send_date: NaiveDateTime,
    message: String,
}


pub async fn new_message_db(
    pool: &MySqlPool,
    message: &str,
    channel_id: i32,
    user_id: i32,
) -> Result<u64, String> {
    let result = sqlx::query!(
        "INSERT INTO messages (ID_channel, ID_expeditor, message) VALUES (?, ?, ?)",
        channel_id,
        user_id,
        message,
    )
    .execute(pool)
    .await
    .map_err(|_| "Database error")?;

    Ok(result.last_insert_id())
}

pub async fn delete_message_db(
    pool: &MySqlPool,
    message_id: i32,
    user_id: i32,
) -> Result<(), String> {
    let result = sqlx::query!(
        "DELETE FROM messages WHERE id = ? AND ID_expeditor = ?",
        message_id,
        user_id,
    )
    .execute(pool)
    .await
    .map_err(|_| "Database error")?;

    if result.rows_affected() == 0 {
        return Err("Message not found or not authorized".into());
    }

    Ok(())
}

pub async fn retrieve_message(
    State(pool): State<MySqlPool>,
    id_channel: i64
) -> Result<Json<Vec<MessageInfo>>, StatusCode> {
    let messages = sqlx::query_as!(
    MessageInfo,
    "SELECT id as `id_message!`, ID_expeditor as `id_expeditor!`, send_date as `send_date!`, message as `message!`
     FROM messages 
     WHERE ID_CHANNEL = ? 
     ORDER BY id DESC 
     LIMIT 20",
    id_channel
    )
    .fetch_all(&pool)
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    
    Ok(Json(messages))
}

