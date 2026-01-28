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


// Fonction pour ajouter un utilisateur dans la DB
pub async fn create_user(
    State(pool): State<MySqlPool>, 
    Json(payload): Json<CreateUser>
) -> impl IntoResponse {
    let hashed = hash(payload.password, DEFAULT_COST).unwrap();
    
    let result = sqlx::query("INSERT INTO users (username, email, password_hash) VALUES (?, ?, ?)")
        .bind(&payload.username)
        .bind(&payload.email)
        .bind(&hashed)
        .execute(&pool)
        .await;

    match result {
        Ok(_) => (StatusCode::CREATED, "User created").into_response(),
        Err(_) => (StatusCode::BAD_REQUEST, "Email already exists").into_response(),
    }
}

// Fonction pour connecter un utilisateur (Attribution de JWT)
pub async fn login_user(
    State(pool): State<MySqlPool>, 
    Json(payload): Json<Login>
) -> impl IntoResponse {
    let result = sqlx::query("SELECT ID_users, password_hash FROM users WHERE email = ?")
        .bind(&payload.email)
        .fetch_optional(&pool)
        .await;

    if let Ok(Some(row)) = result {
        let password_hash: String = row.get("password_hash");
        // CORRECTION ICI : On récupère la colonne "ID_users"
        let id: i32 = row.get("ID_users"); 

        if bcrypt::verify(payload.password, &password_hash).unwrap() {
            if let Ok(token) = jwt::create(&id.to_string()) {
                // Renvoi du token si l'authentification est réussie
                return (StatusCode::OK, token).into_response();
            }
        }
    }
    
    (StatusCode::UNAUTHORIZED, "Incorrect e-mail or password").into_response()
}