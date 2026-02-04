use axum::{extract::{Json, State, Path}, http::StatusCode, response::IntoResponse, Extension};
use serde::{Deserialize, Serialize};
use sqlx::MySqlPool;
use crate::services::channel_service;
use crate::errors::ServiceError;

#[derive(Deserialize)] pub struct CreateChannel { pub name: String }
#[derive(Serialize)] pub struct ChannelInfo { pub id_channel: i32, pub name: String }
#[derive(Serialize)] pub struct ChannelDetailsResponse { pub name: String, pub message_count: i64 }
#[derive(Deserialize)] pub struct UpdateChannel { pub name: String }

pub async fn create_channel(State(pool): State<MySqlPool>, Extension(user_id): Extension<i32>, Path(server_id): Path<i32>, Json(payload): Json<CreateChannel>) -> impl IntoResponse {
    match channel_service::create_channel(&pool, user_id, server_id, payload.name).await {
        Ok(id) => (StatusCode::CREATED, Json(id)).into_response(),
        Err(ServiceError::NotOwner) => StatusCode::FORBIDDEN.into_response(),
        Err(_) => StatusCode::INTERNAL_SERVER_ERROR.into_response(),
    }
}

pub async fn delete_channel(State(pool): State<MySqlPool>, Extension(user_id): Extension<i32>, Path(channel_id): Path<i32>) -> impl IntoResponse {
    match channel_service::delete_channel(&pool, user_id, channel_id).await {
        Ok(_) => StatusCode::OK.into_response(),
        Err(ServiceError::NotOwner) => StatusCode::FORBIDDEN.into_response(),
        Err(_) => StatusCode::NOT_FOUND.into_response(),
    }
}

pub async fn get_server_channels(
    State(pool): State<MySqlPool>,
    Extension(user_id): Extension<i32>,
    Path(server_id): Path<i32>,
) -> impl IntoResponse {
    match channel_service::get_server_channels(&pool, user_id, server_id).await {
        Ok(data) => (
            StatusCode::OK, 
            Json(data.into_iter().map(|(id, name)| ChannelInfo { id_channel: id, name }).collect::<Vec<_>>())
        ).into_response(),
        Err(ServiceError::NotServerMember) => StatusCode::FORBIDDEN.into_response(),
        Err(_) => StatusCode::INTERNAL_SERVER_ERROR.into_response(),
    }
}

pub async fn get_channel_details(State(pool): State<MySqlPool>, Extension(user_id): Extension<i32>, Path(id): Path<i32>) -> impl IntoResponse {
    match channel_service::get_channel_details(&pool, user_id, id).await {
        Ok((name, count)) => (StatusCode::OK, Json(ChannelDetailsResponse { name, message_count: count })).into_response(),
        Err(ServiceError::Forbidden) => StatusCode::FORBIDDEN.into_response(),
        Err(_) => StatusCode::NOT_FOUND.into_response(),
    }
}

pub async fn update_channel(State(pool): State<MySqlPool>, Extension(user_id): Extension<i32>, Path(id): Path<i32>, Json(payload): Json<UpdateChannel>) -> impl IntoResponse {
    match channel_service::update_channel(&pool, user_id, id, payload.name).await {
        Ok(_) => StatusCode::OK.into_response(),
        Err(ServiceError::NotOwner) => StatusCode::FORBIDDEN.into_response(),
        Err(_) => StatusCode::NOT_FOUND.into_response(),
    }
}