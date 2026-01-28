use axum::{
    routing::{get, post},
    extract::{Json, State, Path},
    response::IntoResponse,
    Router,
    serve,
};
use std::net::SocketAddr;
use tokio::net::TcpListener;
use serde::Deserialize;
use sqlx::MySqlPool;
use bcrypt::{hash, DEFAULT_COST};
use jsonwebtoken::{encode, decode, Header, Algorithm, Validation, EncodingKey, DecodingKey};

#[derive(Deserialize)]
struct CreateUser {
    username: String,
    email: String,
    password: String,
    statut: Option<String>
}

#[derive(Deserialize)] 
struct Login {
    email: String,
    password: String 
}

async fn create_user(State(pool): State<MySqlPool>, Json(payload): Json<CreateUser>) -> impl IntoResponse {
    let hashed = hash(payload.password, DEFAULT_COST).unwrap();
    sqlx::query!(
    "INSERT INTO users (username, email, password_hash) VALUES (?, ?, ?)",
    payload.username,
    payload.email,
    hashed,
    )
    .execute(&pool)
    .await;
    
    
    "User created"
}

async fn login_user(State(pool): State<MySqlPool>, Json(payload): Json<Login>) -> impl IntoResponse {
    let result = sqlx::query!(
    "SELECT password_hash FROM users WHERE email = ?",
    payload.email
    )
    .fetch_optional(&pool)
    .await
    .unwrap();

    if let Some(user_record) = result {
        if bcrypt::verify(payload.password, &user_record.password_hash).unwrap(){
            return "User logged in";
        }
    }
    "Incorrect e-mail or password"
}

#[tokio::main]
async fn main() {

}