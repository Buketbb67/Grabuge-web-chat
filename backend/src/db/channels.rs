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

#[derive(Serialize)]
pub struct ChannelDetailsResponse {
    pub name: String,
    pub message_count: i64,
}

#[derive(Deserialize)]
pub struct UpdateChannel {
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

pub async fn get_channel_details(
    State(pool): State<MySqlPool>,
    // axum::Extension(_user_id): axum::Extension<i32>,
    Path(id): Path<i32>,
) -> impl IntoResponse {

    let channel_row = sqlx::query!(
        "SELECT name FROM channels WHERE id = ?",
        id
    )
    .fetch_one(&pool)
    .await
    .unwrap();

    let count_row = sqlx::query!(
        "SELECT COUNT(id) as count FROM messages WHERE ID_channel = ?",
        id 
    )
    .fetch_one(&pool)
    .await
    .unwrap();

    let response = ChannelDetailsResponse {
        name: channel_row.name,
        message_count: count_row.count,
    };

    (StatusCode::OK, Json(response)).into_response()
}

pub async fn update_channel(
    State(pool): State<MySqlPool>,
    // axum::Extension(_user_id): axum::Extension<i32>,
    Path(id): Path<i32>,
    Json(payload): Json<UpdateChannel>,
) -> impl IntoResponse {

    let result = sqlx::query!(
        "UPDATE channels SET name = ? WHERE id = ?",
        payload.name,
        id
    )
    .execute(&pool)
    .await
    .unwrap();

    if result.rows_affected() > 0 {
        StatusCode::OK.into_response()
    } else {
        (StatusCode::NOT_FOUND, "Channel not found").into_response()
    }
}