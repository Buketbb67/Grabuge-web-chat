use axum::{
    extract::{Json, State},
    http::StatusCode,
    response::IntoResponse,
};
use serde::Deserialize;
use sqlx::{MySqlPool, Row};
use bcrypt::{hash, DEFAULT_COST};
use crate::utils::jwt;

#[derive(Deserialize)]
pub struct CreateServer{
    pub name: String,
    pub owner_id: i32
}

pub async fn create_server(
    State(pool): State<MySqlPool>, 
    Json(payload): Json<CreateServer>
) -> impl IntoResponse {
    
}