use sqlx::{MySqlPool, FromRow};
use chrono::NaiveDateTime;
use axum::{
    extract::State,
    response::Json,
    http::StatusCode,
};
use serde::Serialize;

#[derive(Debug, Clone, FromRow, Serialize)]
struct message_info {
    id_message: i64,
    id_expeditor: i64,
    send_date: NaiveDateTime,
    message: String,
}

#[derive(Debug, Clone, FromRow, Serialize)]
struct user_info {
    id_user: i64,
    name: String,
    email: String,
    statut: String,
}

#[derive(Debug, Clone, FromRow, Serialize)]
struct channel_info {
    id_channel: i64,
    name: String,
}

#[derive(Debug, Clone, FromRow, Serialize)]
struct server_access {
    id_serv: i64,
    role: String,
}

/// Retrieve the info of the last 20 messages from a channel
async fn retrieve_message(
    State(pool): State<MySqlPool>,
    id_channel: i64
) -> Result<Json<Vec<message_info>>, StatusCode> {
    let messages = sqlx::query_as!(
        message_info,
        "SELECT ID_message as id_message, ID_expeditor as id_expeditor, send_date, message 
         FROM MESSAGE 
         WHERE ID_CHANNEL = ? 
         ORDER BY ID_message DESC 
         LIMIT 20",
        id_channel
    )
    .fetch_all(&pool)
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    
    Ok(Json(messages))
}

/// Retrieve user info
async fn retrieve_user(
    State(pool): State<MySqlPool>,
    id_user: i64
) -> Result<Json<user_info>, StatusCode> {
    let user_data = sqlx::query_as!(
        user_info,
        "SELECT ID_user as id_user, name, email, statut 
         FROM USER 
         WHERE ID_user = ?",
        id_user
    )
    .fetch_one(&pool)
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    
    Ok(Json(user_data))
}

/// Retrieve channels from a server
async fn retrieve_channel(
    State(pool): State<MySqlPool>,
    id_server: i64
) -> Result<Json<Vec<channel_info>>, StatusCode> {
    let channel_data = sqlx::query_as!(
        channel_info,
        "SELECT ID_channel as id_channel, name
         FROM CHANNEL 
         WHERE ID_server = ? 
         ORDER BY ID_channel",
        id_server
    )
    .fetch_all(&pool)
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    
    Ok(Json(channel_data))
}

/// Retrieve user's accessible servers
async fn retrieve_accessed_server(
    State(pool): State<MySqlPool>,
    id_user: i64
) -> Result<Json<Vec<server_access>>, StatusCode> {
    let server_list = sqlx::query_as!(
        server_access,
        "SELECT ID_serv as id_serv, role
         FROM list_user_and_server 
         WHERE role != 'banned' AND ID_user = ?",
        id_user
    )
    .fetch_all(&pool)
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    
    Ok(Json(server_list))
}