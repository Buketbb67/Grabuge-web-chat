use sqlx::{MySqlPool, FromRow};
use chrono::NaiveDateTime;
use axum::{
    extract::State,
    response::Json,
    http::StatusCode,
};
use serde::Serialize;

#[derive(Debug, Clone, FromRow, Serialize)]
pub struct MessageInfo {
    id_message: i64,
    id_expeditor: i64,
    send_date: NaiveDateTime,
    message: String,
}

#[derive(Debug, Clone, FromRow, Serialize)]
pub struct UserInfo {
    id_user: i64,
    username: String,
    email: String,
    statut: String,
}

#[derive(Debug, Clone, FromRow, Serialize)]
pub struct ChannelInfo {
    id_channel: i64,
    name: String,
}

#[derive(Debug, Clone, FromRow, Serialize)]
pub struct ServerAccess {
    id_serv: i64,
    role: String,
}

/// Retrieve the info of the last 20 messages from a channel
pub async fn retrieve_message(
    State(pool): State<MySqlPool>,
    id_channel: i64
) -> Result<Json<Vec<MessageInfo>>, StatusCode> {
    let messages = sqlx::query_as!(
    MessageInfo,
    "SELECT id as `id_message!`, ID_expeditor as `id_expeditor!`, send_date as `send_date!`, message as `message!`
     FROM messages 
     WHERE ID_CHANNEL = ? 
     ORDER BY id DESC 
     LIMIT 20",
    id_channel
    )
    .fetch_all(&pool)
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    
    Ok(Json(messages))
}


/// Retrieve user info
pub async fn retrieve_user(
    State(pool): State<MySqlPool>,
    id_user: i64
) -> Result<Json<UserInfo>, StatusCode> {
    let user_data = sqlx::query_as!(
    UserInfo,
    "SELECT ID_users as `id_user!`, username as `username!`, email as `email!`, statut as `statut!`
     FROM users 
     WHERE ID_users = ?",
    id_user
    )
    .fetch_one(&pool)
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    
    Ok(Json(user_data))
}

/// Retrieve channels from a server
pub async fn retrieve_channel(
    State(pool): State<MySqlPool>,
    id_server: i64
) -> Result<Json<Vec<ChannelInfo>>, StatusCode> {
    let channel_data = sqlx::query_as!(
        ChannelInfo,
        "SELECT id as `id_channel!`, name as `name!`
         FROM channels 
         WHERE ID_server = ? 
         ORDER BY id",
        id_server
    )
    .fetch_all(&pool)
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    
    Ok(Json(channel_data))
}

/// Retrieve user's accessible servers
pub async fn retrieve_accessed_server(
    State(pool): State<MySqlPool>,
    id_user: i64
) -> Result<Json<Vec<ServerAccess>>, StatusCode> {
    let server_list = sqlx::query_as!(
        ServerAccess,
        "SELECT ID_server as `id_serv!`, role as `role!`
         FROM list_user_and_server 
         WHERE role != 'banned' AND ID_user = ?",
        id_user
    )
    .fetch_all(&pool)
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    
    Ok(Json(server_list))
}