use axum::{
    extract::{Json, State, Path},
    http::StatusCode,
    response::IntoResponse,
};
use serde::{Deserialize, Serialize};
use sqlx::MySqlPool;

#[derive(Deserialize)]
pub struct CreateServer {
    pub name: String,
}

#[derive(Deserialize)]
pub struct MemberAction {
    pub server_id: i32,
    pub user_id: i32,
}

#[derive(Serialize, sqlx::FromRow)]
pub struct UserServer {
    pub id_serv: i32,
    pub name: String, 
    pub role: String,
}

pub async fn create_server(
    State(pool): State<MySqlPool>,
    Json(payload): Json<CreateServer>,
) -> impl IntoResponse {
    let result = sqlx::query!(
        "INSERT INTO servers (name) VALUES (?)",
        payload.name
    )
    .execute(&pool)
    .await;

    match result {
        Ok(res) => (StatusCode::CREATED, Json(res.last_insert_id())).into_response(),
        Err(_) => (StatusCode::INTERNAL_SERVER_ERROR, "Failed to create server").into_response(),
    }
}

pub async fn delete_server(
    State(pool): State<MySqlPool>,
    Path(server_id): Path<i32>,
) -> impl IntoResponse {
    let result = sqlx::query!(
        "DELETE FROM servers WHERE ID_servers = ?",
        server_id
    )
    .execute(&pool)
    .await;

    match result {
        Ok(res) if res.rows_affected() > 0 => StatusCode::OK.into_response(),
        _ => (StatusCode::NOT_FOUND, "Server not found").into_response(),
    }
}

pub async fn join_server(
    State(pool): State<MySqlPool>,
    Json(payload): Json<MemberAction>,
) -> impl IntoResponse {
    let result = sqlx::query!(
        "INSERT INTO list_user_and_server (ID_server, ID_user) VALUES (?, ?)",
        payload.server_id,
        payload.user_id
    )
    .execute(&pool)
    .await;

    match result {
        Ok(_) => StatusCode::OK.into_response(),
        Err(_) => (StatusCode::BAD_REQUEST, "User already in server or invalid ID").into_response(),
    }
}


pub async fn leave_server(
    State(pool): State<MySqlPool>,
    Path(server_id): Path<i32>,
    axum::Extension(user_id): axum::Extension<i32>, 
) -> impl IntoResponse {
    let result = sqlx::query!(
        "DELETE FROM list_user_and_server WHERE ID_server = ? AND ID_user = ?",
        server_id,
        user_id
    )
    .execute(&pool)
    .await;

    match result {
        Ok(res) if res.rows_affected() > 0 => StatusCode::OK.into_response(),
        _ => (StatusCode::NOT_FOUND, "Member not found").into_response(),
    }
}

pub async fn get_user_servers(
    State(pool): State<MySqlPool>,
    Path(user_id): Path<i32>, 
) -> impl IntoResponse {
    
    let result = sqlx::query_as!(
        UserServer,
        r#"
        SELECT 
            s.ID_servers as `id_serv!`, 
            s.name as `name!`, 
            l.role as `role!` 
        FROM servers s
        JOIN list_user_and_server l ON s.ID_servers = l.ID_server
        WHERE l.ID_user = ? AND l.role != 'banned'
        "#,
        user_id
    )
    .fetch_all(&pool)
    .await;

    match result {
        Ok(servers) => (StatusCode::OK, Json(servers)).into_response(),
        Err(e) => {
            eprintln!("Database error: {}", e);
            (StatusCode::INTERNAL_SERVER_ERROR, "Failed to fetch servers").into_response()
        }
    }
}