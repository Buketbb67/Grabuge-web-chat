use axum::{
    extract::{Json, State},
    http::StatusCode,
    response::IntoResponse,
};
use serde::{Deserialize, Serialize};
use sqlx::MySqlPool;
use bcrypt::{hash, DEFAULT_COST};
use crate::utils::jwt;

use crate::db::auth as db_auth;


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
    let hashed_password = match hash(payload.password, DEFAULT_COST) {
        Ok(h) => h,
        Err(_) => return (StatusCode::INTERNAL_SERVER_ERROR, "Error hashing password").into_response(),
    };

    match db_auth::create_user_db(&pool, payload.username, payload.email, hashed_password).await {
        Ok(user_id) => (StatusCode::CREATED, Json(user_id)).into_response(),
        Err(_) => {
            (StatusCode::BAD_REQUEST, "This email is already registered").into_response()
        }
}
}

pub async fn login_user(
    State(pool): State<MySqlPool>, 
    Json(payload): Json<Login>
) -> impl IntoResponse {
    let user_data = match db_auth::login_user_db(&pool, payload.email).await {
        Ok(Some(data)) => data,
        _ => return (StatusCode::UNAUTHORIZED, "Incorrect e-mail or password").into_response(),
    };

    let (user_id, password_hash) = user_data;

    let is_valid = bcrypt::verify(&payload.password, &password_hash).unwrap_or(false);
    if !is_valid {
        return (StatusCode::UNAUTHORIZED, "Incorrect e-mail or password").into_response();
    }

    match jwt::create(&user_id.to_string()) {
        Ok(token) => (
            StatusCode::OK, 
            Json(LoginResponse { token, user_id })
        ).into_response(),
        Err(_) => (
            StatusCode::INTERNAL_SERVER_ERROR, 
            "Error generating token"
        ).into_response(),
    }
}