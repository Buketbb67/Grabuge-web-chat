use axum::{
    extract::{Json, State, Path},
    http::StatusCode,
    response::IntoResponse,
    Extension,
};
use serde::{Deserialize, Serialize};
use sqlx::MySqlPool;
use crate::db::channels as db_channels;

#[derive(Deserialize)]
pub struct CreateChannel {
    pub name: String,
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
    Extension(_user_id): Extension<i32>,
    Path(server_id): Path<i32>,
    Json(payload): Json<CreateChannel>,
) -> impl IntoResponse {
    match db_channels::create_channel_db(&pool, payload.name, server_id).await {
        Ok(id) => (StatusCode::CREATED, Json(id)).into_response(),
        Err(e) => {
            eprintln!("Error while trying to create channel: {}", e);
            (StatusCode::INTERNAL_SERVER_ERROR, "Failed to create channel").into_response()
        }
    }
}

pub async fn delete_channel(
    State(pool): State<MySqlPool>,
    Extension(_user_id): Extension<i32>,
    Path(channel_id): Path<i32>,
) -> impl IntoResponse {
    match db_channels::delete_channel_db(&pool, channel_id).await {
        Ok(rows) if rows > 0 => StatusCode::OK.into_response(),
        Ok(_) => (StatusCode::NOT_FOUND, "Channel not found").into_response(),
        Err(e) => {
            eprintln!("DB Error: {}", e);
            (StatusCode::INTERNAL_SERVER_ERROR, "Internal server error").into_response()
        }
    }
}

pub async fn get_server_channels(
    State(pool): State<MySqlPool>,
    Extension(_user_id): Extension<i32>,
    Path(server_id): Path<i32>,
) -> impl IntoResponse {
    match db_channels::get_server_channels_db(&pool, server_id).await {
        Ok(data) => {
            let channels: Vec<ChannelInfo> = data
                .into_iter()
                .map(|(id_channel, name)| ChannelInfo { id_channel, name })
                .collect();
            
            (StatusCode::OK, Json(channels)).into_response()
        }
        Err(e) => {
            eprintln!("DB Error: {}", e);
            StatusCode::INTERNAL_SERVER_ERROR.into_response()
        }
    }
}

pub async fn get_channel_details(
    State(pool): State<MySqlPool>,
    Extension(_user_id): Extension<i32>,
    Path(id): Path<i32>,
) -> impl IntoResponse {
    match db_channels::get_channel_details_db(&pool, id).await {
        Ok((name, count)) => {
            let response = ChannelDetailsResponse {
                name,
                message_count: count,
            };
            (StatusCode::OK, Json(response)).into_response()
        }
        Err(_) => {
            (StatusCode::NOT_FOUND, "Channel not found").into_response()
        }
    }
}

pub async fn update_channel(
    State(pool): State<MySqlPool>,
    Extension(_user_id): Extension<i32>,
    Path(id): Path<i32>,
    Json(payload): Json<UpdateChannel>,
) -> impl IntoResponse {
    match db_channels::update_channel_db(&pool, id, payload.name).await {
        Ok(rows) if rows > 0 => StatusCode::OK.into_response(),
        Ok(_) => (StatusCode::NOT_FOUND, "Channel not found.").into_response(),
        Err(e) => {
            eprintln!("DB Error: {}", e);
            StatusCode::INTERNAL_SERVER_ERROR.into_response()
        }
    }
    
}