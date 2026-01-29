use axum::{
    extract::{Json, State, Path},
    http::StatusCode,
    response::IntoResponse,
};
use serde::{Deserialize, Serialize};
use sqlx::MySqlPool;

#[derive(Deserialize)]
pub struct CreateChannel {
    pub name: String,
    pub server_id: i32,
}

#[derive(Serialize, sqlx::FromRow)]
pub struct ChannelInfo {
    pub id_channel: i32,
    pub name: String,
}

pub async fn create_channel(
    State(pool): State<MySqlPool>,
    Json(payload): Json<CreateChannel>,
) -> impl IntoResponse {
    let result = sqlx::query!(
        "INSERT INTO channels (name, ID_server) VALUES (?, ?)",
        payload.name,
        payload.server_id
    )
    .execute(&pool)
    .await;

    match result {
        Ok(res) => (StatusCode::CREATED, Json(res.last_insert_id())).into_response(),
        Err(_) => (StatusCode::INTERNAL_SERVER_ERROR, "Failed to create channel").into_response(),
    }
}

pub async fn delete_channel(
    State(pool): State<MySqlPool>,
    Path(channel_id): Path<i32>,
) -> impl IntoResponse {
    let result = sqlx::query!(
        "DELETE FROM channels WHERE id = ?",
        channel_id
    )
    .execute(&pool)
    .await;

    match result {
        Ok(res) if res.rows_affected() > 0 => StatusCode::OK.into_response(),
        _ => (StatusCode::NOT_FOUND, "Channel not found").into_response(),
    }
}

pub async fn get_server_channels(
    State(pool): State<MySqlPool>,
    Path(server_id): Path<i32>,
) -> impl IntoResponse {
    let result = sqlx::query_as!(
        ChannelInfo,
        "SELECT id as `id_channel!`, name as `name!`
         FROM channels 
         WHERE ID_server = ? 
         ORDER BY id",
        server_id
    )
    .fetch_all(&pool)
    .await;

    match result {
        Ok(channels) => (StatusCode::OK, Json(channels)).into_response(),
        Err(_) => StatusCode::INTERNAL_SERVER_ERROR.into_response(),
    }
}