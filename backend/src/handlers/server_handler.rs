use axum::{
    extract::{Json, State, Path},
    http::StatusCode,
    response::IntoResponse,
    Extension,
};
use serde::{Deserialize, Serialize};
use sqlx::MySqlPool;
use crate::db::servers as db_servers;

#[derive(Deserialize)]
pub struct CreateServer {
    pub name: String,
}

#[derive(Serialize)]
pub struct ServerDetailsResponse {
    pub name: String,
    pub member_count: i64,
}

#[derive(Serialize)]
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

pub async fn create_server(
    State(pool): State<MySqlPool>,
    Extension(user_id): Extension<i32>, 
    Json(payload): Json<CreateServer>,
) -> impl IntoResponse {
    match db_servers::create_server_db(&pool, user_id, payload.name).await {
        Ok(id) => (StatusCode::CREATED, Json(id)).into_response(),
        Err(e) => {
            eprintln!("DB Error: {}", e);
            (StatusCode::INTERNAL_SERVER_ERROR, "Could not create server").into_response()
        }
    }
}

pub async fn update_server(
    State(pool): State<MySqlPool>,
    Extension(_user_id): Extension<i32>,
    Path(server_id): Path<i32>,
    Json(payload): Json<UpdateServer>,
) -> impl IntoResponse {
    match db_servers::update_server_db(&pool, server_id, payload.name).await {
        Ok(rows) if rows > 0 => StatusCode::OK.into_response(),
        Ok(_) => (StatusCode::NOT_FOUND, "Server not found.").into_response(),
        Err(e) => {
            eprintln!("DB Error: {}", e);
            StatusCode::INTERNAL_SERVER_ERROR.into_response()
        }
    }
}

pub async fn get_server_details(
    State(pool): State<MySqlPool>,
    Extension(_user_id): Extension<i32>,
    Path(server_id): Path<i32>,
) -> impl IntoResponse {
    match db_servers::get_server_details_db(&pool, server_id).await {
        Ok((name, member_count)) => {
            let response = ServerDetailsResponse {
                name,
                member_count,
            };
            (StatusCode::OK, Json(response)).into_response()
        },
        Err(_) => (StatusCode::NOT_FOUND, "Server not found.").into_response(),
    }
}

pub async fn list_server_members(
    State(pool): State<MySqlPool>,
    Path(server_id): Path<i32>,
) -> impl IntoResponse {
    match db_servers::list_server_members_db(&pool, server_id).await {
        Ok(data) => {
            let members: Vec<ServerMember> = data
                .into_iter()
                .map(|(username, role_raw)| ServerMember {
                    username,
                    role: match role_raw.as_str() {
                        "owner" => UserRole::Owner,
                        "admin" => UserRole::Admin,
                        "banned" => UserRole::Banned,
                        _ => UserRole::Member,
                    },
                })
                .collect();

            (StatusCode::OK, Json(MembersListResponse { members })).into_response()
        }
        Err(e) => {
            eprintln!("Error {}", e);
            StatusCode::INTERNAL_SERVER_ERROR.into_response()
        }
    }
}

pub async fn delete_server(
    State(pool): State<MySqlPool>,
    axum::Extension(_user_id): axum::Extension<i32>,
    Path(server_id): Path<i32>,
) -> impl IntoResponse {
    match db_servers::delete_server_db(&pool, server_id).await {
        Ok(rows) if rows > 0 => StatusCode::OK.into_response(),
        Ok(_) => (StatusCode::NOT_FOUND, "Server not found.").into_response(),
        Err(e) => {
            eprintln!("DB Error: {}", e);
            (StatusCode::INTERNAL_SERVER_ERROR, "Could not delete server").into_response()
        }
    }
}

pub async fn join_server(
    State(pool): State<MySqlPool>,
    Extension(user_id): Extension<i32>,
    Path(server_id): Path<i32>, 
) -> impl IntoResponse {
    match db_servers::join_server_db(&pool, server_id, user_id).await {
        Ok(_) => StatusCode::OK.into_response(),
        Err(e) => {
            eprintln!("Join error: {}", e);
            (StatusCode::BAD_REQUEST, "User already in server or invalid ID.").into_response()
        },
    }
}

pub async fn leave_server(
    State(pool): State<MySqlPool>,
    axum::Extension(user_id): axum::Extension<i32>,
    Path(server_id): Path<i32>,
) -> impl IntoResponse {
    match db_servers::leave_server_db(&pool, server_id, user_id).await {
        Ok(rows) if rows > 0 => StatusCode::OK.into_response(),
        _ => (StatusCode::NOT_FOUND, "Member not found").into_response(),
    }
}

pub async fn get_user_servers(
    State(pool): State<MySqlPool>,
    Extension(id): Extension<i32>,
) -> impl IntoResponse {
    match db_servers::get_user_servers_db(&pool, id).await {
        Ok(servers) => {
            let response: Vec<UserServer> = servers
                .into_iter()
                .map(|(id_serv, name, role)| UserServer { id_serv, name, role })
                .collect();
            (StatusCode::OK, Json(response)).into_response()
        }
        Err(e) => {
            eprintln!("Database error: {}", e);
            (StatusCode::INTERNAL_SERVER_ERROR, "Failed to fetch servers").into_response()
        }
    }
}