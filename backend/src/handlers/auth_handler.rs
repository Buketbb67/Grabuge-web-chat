use axum::{
    extract::{Json, State},
    http::StatusCode,
    response::IntoResponse,
};
use serde::{Deserialize, Serialize};
use sqlx::MySqlPool;
use crate::services::auth_service;
use crate::errors::ServiceError;

#[derive(Deserialize)]
pub struct CreateUser {
    pub username: String,
    pub email: String,
    pub password: String,
}

#[derive(Deserialize)] 
pub struct Login {
    pub email: String,
    pub password: String 
}

#[derive(Serialize)]
pub struct LoginResponse {
    pub token: String,
    pub user_id: i32,
}

pub async fn create_user(
    State(pool): State<MySqlPool>, 
    Json(payload): Json<CreateUser>
) -> impl IntoResponse {
    match auth_service::register(&pool, payload.username, payload.email, payload.password).await {
        Ok(user_id) => (StatusCode::CREATED, Json(user_id)).into_response(),
        Err(ServiceError::DatabaseError) => {
            (StatusCode::BAD_REQUEST, "This email is already registered").into_response()
        }
        Err(_) => StatusCode::INTERNAL_SERVER_ERROR.into_response(),
    }
}

pub async fn login_user(
    State(pool): State<MySqlPool>, 
    Json(payload): Json<Login>
) -> impl IntoResponse {
    match auth_service::login(&pool, payload.email, payload.password).await {
        Ok(result) => (
            StatusCode::OK, 
            Json(LoginResponse { 
                token: result.token, 
                user_id: result.user_id 
            })
        ).into_response(),
        Err(ServiceError::InvalidCredentials) => {
            (StatusCode::UNAUTHORIZED, "Incorrect e-mail or password").into_response()
        }
        Err(_) => StatusCode::INTERNAL_SERVER_ERROR.into_response(),
    }
}