use axum::{extract::{Json, State, Path}, http::StatusCode, response::IntoResponse, Extension};
use serde::{Deserialize, Serialize};
use sqlx::MySqlPool;
use crate::services::message_service;
use crate::errors::ServiceError;

#[derive(Deserialize)] pub struct CreateMessage { pub message: String }

#[derive(Serialize)]
pub struct MessageResponse {
    pub id_message: i32,
    pub id_expeditor: i32,
    pub username: String, 
    pub message: String,
    pub send_date: String,
}

pub async fn send_message(
    State(pool): State<MySqlPool>,
    Extension(user_id): Extension<i32>,
    Path(channel_id): Path<i32>,
    Json(payload): Json<CreateMessage>,
) -> impl IntoResponse {
    match message_service::create_message(&pool, user_id, channel_id, payload.message).await {
        Ok(id) => (StatusCode::CREATED, Json(id)).into_response(),
        Err(ServiceError::NotChannelMember) => (StatusCode::FORBIDDEN, "Not a member").into_response(),
        Err(_) => StatusCode::INTERNAL_SERVER_ERROR.into_response(),
    }
}

pub async fn delete_message(
    State(pool): State<MySqlPool>,
    Extension(user_id): Extension<i32>,
    Path(message_id): Path<i32>,
) -> impl IntoResponse {
    match message_service::delete_message(&pool, user_id, message_id).await {
        Ok(_) => StatusCode::OK.into_response(),
        Err(_) => (StatusCode::NOT_FOUND, "Message not found or unauthorized").into_response(),
    }
}

pub async fn get_channel_messages(
    State(pool): State<MySqlPool>,
    Extension(user_id): Extension<i32>,
    Path(channel_id): Path<i32>,
) -> impl IntoResponse {
    match message_service::get_channel_messages(&pool, user_id, channel_id).await {
        Ok(data) => {
            let res: Vec<MessageResponse> = data.into_iter().map(|m| MessageResponse {
                id_message: m.id_message,
                id_expeditor: m.id_expeditor,
                username: m.username,
                message: m.content,
                send_date: m.send_date.format("%Y-%m-%d %H:%M:%S").to_string(),
            }).collect();
            (StatusCode::OK, Json(res)).into_response()
        }
        Err(ServiceError::NotChannelMember) => StatusCode::FORBIDDEN.into_response(),
        Err(_) => StatusCode::INTERNAL_SERVER_ERROR.into_response(),
    }
}

pub async fn update_message(
    State(pool): State<MySqlPool>,
    Extension(user_id): Extension<i32>,
    Path(id): Path<i32>,
    message: String
) -> impl IntoResponse {
    match message_service::update_message(&pool, id, message,user_id).await {
        Ok(_) => StatusCode::OK.into_response(),
        Err(_) => (StatusCode::NOT_FOUND, "Message not found or unauthorized").into_response(),
    }
}