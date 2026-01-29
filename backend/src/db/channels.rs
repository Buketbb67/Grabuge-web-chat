use sqlx::{MySqlPool, FromRow};
use chrono::NaiveDateTime;
use axum::{
    extract::State,
    response::Json,
    http::StatusCode,
};
use serde::Serialize;

#[derive(Debug, Clone, FromRow, Serialize)]
pub struct ChannelInfo {
    id_channel: i64,
    name: String,
}

pub async fn new_channel_db(
    pool: &MySqlPool,
    name: &str,
    server_id: i32,
) -> Result<u64, String> {
    let result = sqlx::query!(
        "INSERT INTO channels (name, ID_server) VALUES (?, ?)", 
        name,
        server_id,
    )
    .execute(pool)
    .await
    .map_err(|e| format!("Database error: {}", e))?;

    Ok(result.last_insert_id())
}

pub async fn delete_channel_db(
    pool: &MySqlPool,
    channel_id: i32,
) -> Result<(), String> {
    let result = sqlx::query!(
        "DELETE FROM channels WHERE id = ?",
        channel_id,
    )
    .execute(pool)
    .await
    .map_err(|_| "Database error")?;

    if result.rows_affected() == 0 {
        return Err("Channel not found or not authorized".into());
    }

    Ok(())
}

/// Retrieve channels from a server
pub async fn retrieve_channel(
    State(pool): State<MySqlPool>,
    id_server: i64
) -> Result<Json<Vec<ChannelInfo>>, StatusCode> {
    let channel_data = sqlx::query_as!(
        ChannelInfo,
        "SELECT id as `id_channel!`, name as `name!`
         FROM channels 
         WHERE ID_server = ? 
         ORDER BY id",
        id_server
    )
    .fetch_all(&pool)
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    
    Ok(Json(channel_data))
}