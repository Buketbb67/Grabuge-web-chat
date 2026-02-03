use axum::{
    extract::{Json, State, Path},
    http::StatusCode,
    response::IntoResponse,
    Extension,
};
use serde::{Deserialize, Serialize};
use sqlx::MySqlPool;
use crate::db::messages as db_messages;

#[derive(Deserialize)]
pub struct CreateMessage {
    pub message: String,
}

#[derive(Serialize)]
pub struct MessageInfo {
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
    match db_messages::send_message_db(&pool, user_id,channel_id, payload.message).await {
        Ok(res) => (StatusCode::CREATED, Json(res)).into_response(),
        Err(e) => {
            eprintln!("DB Error: {}", e);
            (StatusCode::INTERNAL_SERVER_ERROR, "Failed to send message").into_response()
        }
    }
}

pub async fn delete_message(
    State(pool): State<MySqlPool>,
    Extension(user_id): Extension<i32>,
    Path(message_id): Path<i32>,
) -> impl IntoResponse {
    match db_messages::delete_message_db(&pool, user_id, message_id).await {
        Ok(rows) if rows > 0 => StatusCode::OK.into_response(),
        Ok(_) => (StatusCode::NOT_FOUND, "Message not found").into_response(),
        Err(e) => {
            eprintln!("DB Error: {}", e);
            (StatusCode::NOT_FOUND, "Message not found or unauthorized").into_response()
        }
    }
}

pub async fn get_channel_messages(
    State(pool): State<MySqlPool>,
    Path(channel_id): Path<i32>,
) -> impl IntoResponse {
    match db_messages::get_channel_messages_db(&pool, channel_id).await {
        Ok(data) => {
            let messages: Vec<MessageInfo> = data
                .into_iter()
                .map(|(id, exp, user, msg, date)| MessageInfo {
                    id_message: id,
                    id_expeditor: exp,
                    username: user,
                    message: msg,
                    send_date: date.to_string(),
                })
                .collect();

            (StatusCode::OK, Json(messages)).into_response()
        }
        Err(e) => {
            eprintln!("DB Error: {}", e);
            (StatusCode::INTERNAL_SERVER_ERROR, "Failed to fetch messages").into_response()
        }
    }
}