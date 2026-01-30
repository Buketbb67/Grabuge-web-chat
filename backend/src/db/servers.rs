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
pub struct UpdateServer {
    pub name: String,
}


#[derive(Serialize, sqlx::FromRow)]
pub struct UserServer {
    pub id_serv: i32,
    pub name: String, 
    pub role: String,
}

#[derive(Serialize)]
pub struct ServerDetailsResponse {
    pub name: String,
    pub member_count: i64,
}

#[derive(Serialize, sqlx::Type, Debug)]
#[sqlx(rename_all = "lowercase")]
pub enum UserRole {
    Owner,
    Admin,
    Member,
    Banned,
}

#[derive(Serialize)]
pub struct ServerMember {
    pub username: String,
    pub role: UserRole,
}

#[derive(Serialize)]
pub struct MembersListResponse {
    pub members: Vec<ServerMember>,
}

pub async fn create_server(
    State(pool): State<MySqlPool>,
    axum::Extension(user_id): axum::Extension<i32>, 
    Json(payload): Json<CreateServer>,
) -> impl IntoResponse {

    let mut tx = pool.begin().await.unwrap();
    
    let server_result = sqlx::query!( "INSERT INTO servers (name) VALUES (?)",
        payload.name
    )
    .execute(&mut *tx)
    .await
    .unwrap();

    let server_id = server_result.last_insert_id();

    sqlx::query!("INSERT INTO list_user_and_server (ID_server, ID_user, role) VALUES (?, ?, 'owner')",
        server_id as i32,
        user_id,
    )
    .execute(&mut *tx)
    .await
    .unwrap();

    tx.commit().await.unwrap();

    (StatusCode::CREATED, Json(server_id)).into_response()
}

pub async fn get_server_details(
    State(pool): State<MySqlPool>,
    // axum::Extension(user_id): axum::Extension<i32>,
    Path(server_id): Path<i32>,
) -> impl IntoResponse {

    let server_row = sqlx::query!(
        "SELECT name FROM servers WHERE ID_servers = ?",
        server_id
    )
    .fetch_one(&pool)
    .await
    .unwrap();

    let count_row = sqlx::query!(
        "SELECT COUNT(ID_user) as count FROM list_user_and_server WHERE ID_server = ?",
        server_id 
    )
    .fetch_one(&pool)
    .await
    .unwrap();

    let response = ServerDetailsResponse {
        name: server_row.name,
        member_count: count_row.count,
    };

    (StatusCode::OK, Json(response)).into_response()
}

pub async fn list_server_members(
    State(pool): State<MySqlPool>,
    // axum::Extension(user_id): axum::Extension<i32>,
    Path(server_id): Path<i32>,
) -> impl IntoResponse {

    let rows = sqlx::query!(
        "SELECT u.username, l.role 
         FROM users u 
         JOIN list_user_and_server l ON u.ID_users = l.ID_user 
         WHERE l.ID_server = ?",
        server_id
    )
    .fetch_all(&pool)
    .await
    .unwrap();

    let members: Vec<ServerMember> = rows
    .into_iter()
    .map(|row| {
        ServerMember {
            username: row.username, 

            role: match row.role.as_deref() {
                Some("owner") => UserRole::Owner,
                Some("admin") => UserRole::Admin,
                Some("banned") => UserRole::Banned,
                _ => UserRole::Member,
            },
        }
    })
    .collect();

    (StatusCode::OK, Json(MembersListResponse { members }))
}

pub async fn update_server(
    State(pool): State<MySqlPool>,
    // axum::Extension(user_id): axum::Extension<i32>,
    Path(server_id): Path<i32>,
    Json(payload): Json<UpdateServer>,
) -> impl IntoResponse {

    let result = sqlx::query!(
        "UPDATE servers SET name = ? WHERE ID_servers = ?",
        payload.name,
        server_id
    )
    .execute(&pool)
    .await
    .unwrap();

    if result.rows_affected() > 0 {
        StatusCode::OK.into_response()
    } else {
        (StatusCode::NOT_FOUND, "Server not found").into_response()
    }
}

pub async fn delete_server(
    State(pool): State<MySqlPool>,
    axum::Extension(user_id): axum::Extension<i32>,
    Path(server_id): Path<i32>,
) -> impl IntoResponse {
    let role_check = sqlx::query!(
        "SELECT role FROM list_user_and_server WHERE ID_server = ? AND ID_user = ?",
        server_id,
        user_id
    )
    .fetch_optional(&pool)
    .await
    .unwrap();

    match role_check {
        Some(row) if row.role.as_deref() == Some("owner") => {
            sqlx::query!(
                "DELETE FROM servers WHERE ID_servers = ?",
                server_id
            )
            .execute(&pool)
            .await
            .unwrap();

            StatusCode::OK.into_response()
        }
        Some(_) => {
            (StatusCode::FORBIDDEN, "Only the owner can delete the server").into_response()
        }
        None => {
            (StatusCode::NOT_FOUND, "Server not found or access denied").into_response()
        }
    }
}

pub async fn join_server(
    State(pool): State<MySqlPool>,
    axum::Extension(user_id): axum::Extension<i32>,
    Path(server_id): Path<i32>, 
) -> impl IntoResponse {
    let result = sqlx::query!(
        "INSERT INTO list_user_and_server (ID_server, ID_user) VALUES (?, ?)",
        server_id,
        user_id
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
    axum::Extension(user_id): axum::Extension<i32>,
    Path(server_id): Path<i32>,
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
    axum::Extension(id): axum::Extension<i32>,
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
        id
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