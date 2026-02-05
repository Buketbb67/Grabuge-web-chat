use axum::{extract::{Json, State, Path}, http::StatusCode, response::IntoResponse, Extension};
use serde::{Deserialize, Serialize};
use sqlx::MySqlPool;
use crate::services::server_service;
use crate::errors::ServiceError;

#[derive(Deserialize)] pub struct CreateServer { pub name: String }
#[derive(Serialize)] pub struct ServerDetailsResponse { pub name: String, pub member_count: i64 }
#[derive(Serialize)] pub enum UserRole { Owner, Admin, Member, Banned }
#[derive(Serialize)] pub struct ServerMember { pub username: String, pub role: UserRole }
#[derive(Serialize)] pub struct MembersListResponse { pub members: Vec<ServerMember> }
#[derive(Deserialize)] pub struct UpdateServer { pub name: String }
#[derive(Serialize)] pub struct UserServer { pub id_serv: i32, pub name: String }

#[derive(Deserialize)] pub struct JoinServerPayload { pub code: String }

pub async fn create_server(State(pool): State<MySqlPool>, Extension(user_id): Extension<i32>, Json(payload): Json<CreateServer>) -> impl IntoResponse {
    match server_service::create_server(&pool, user_id, payload.name).await {
        Ok(id) => (StatusCode::CREATED, Json(id)).into_response(),
        Err(_) => StatusCode::INTERNAL_SERVER_ERROR.into_response(),
    }
}

pub async fn update_server(State(pool): State<MySqlPool>, Extension(user_id): Extension<i32>, Path(server_id): Path<i32>, Json(payload): Json<UpdateServer>) -> impl IntoResponse {
    match server_service::update_server(&pool, user_id, server_id, payload.name).await {
        Ok(_) => StatusCode::OK.into_response(),
        Err(ServiceError::NotOwner) => StatusCode::FORBIDDEN.into_response(),
        Err(_) => StatusCode::NOT_FOUND.into_response(),
    }
}

pub async fn get_server_details(State(pool): State<MySqlPool>, Extension(user_id): Extension<i32>, Path(server_id): Path<i32>) -> impl IntoResponse {
    match server_service::get_server_details(&pool, user_id, server_id).await {
        Ok((name, member_count)) => (StatusCode::OK, Json(ServerDetailsResponse { name, member_count })).into_response(),
        Err(ServiceError::NotServerMember) => StatusCode::FORBIDDEN.into_response(),
        Err(_) => StatusCode::NOT_FOUND.into_response(),
    }
}

pub async fn list_server_members(State(pool): State<MySqlPool>, Extension(user_id): Extension<i32>, Path(server_id): Path<i32>) -> impl IntoResponse {
    match server_service::list_members(&pool, user_id, server_id).await {
        Ok(data) => {
            let members = data.into_iter().map(|(username, role)| ServerMember {
                username,
                role: match role.as_str() { "owner" => UserRole::Owner, "admin" => UserRole::Admin, "banned" => UserRole::Banned, _ => UserRole::Member }
            }).collect();
            (StatusCode::OK, Json(MembersListResponse { members })).into_response()
        }
        Err(ServiceError::NotServerMember) => StatusCode::FORBIDDEN.into_response(),
        Err(_) => StatusCode::INTERNAL_SERVER_ERROR.into_response(),
    }
}

pub async fn delete_server(State(pool): State<MySqlPool>, Extension(user_id): Extension<i32>, Path(server_id): Path<i32>) -> impl IntoResponse {
    match server_service::delete_server(&pool, user_id, server_id).await {
        Ok(_) => StatusCode::OK.into_response(),
        Err(ServiceError::NotOwner) => StatusCode::FORBIDDEN.into_response(),
        Err(_) => StatusCode::NOT_FOUND.into_response(),
    }
}



pub async fn join_server(
    State(pool): State<MySqlPool>,
    Extension(user_id): Extension<i32>,
    Json(payload): Json<JoinServerPayload>,
) -> impl IntoResponse {
    match server_service::join_server(&pool, user_id, payload.code).await {
        Ok(_) => StatusCode::OK.into_response(),
        Err(ServiceError::InvalidInviteCode) => (StatusCode::GONE, "Invite code expired or invalid").into_response(),
        Err(ServiceError::AlreadyMember) => (StatusCode::BAD_REQUEST, "Already in server").into_response(),
        Err(_) => StatusCode::INTERNAL_SERVER_ERROR.into_response(),
    }
}

pub async fn leave_server(State(pool): State<MySqlPool>, Extension(user_id): Extension<i32>, Path(server_id): Path<i32>) -> impl IntoResponse {
    match server_service::leave_server(&pool, user_id, server_id).await {
        Ok(_) => StatusCode::OK.into_response(),
        Err(ServiceError::OwnerMustTransferOwnership) => (StatusCode::BAD_REQUEST, "Transfer ownership first").into_response(),
        Err(_) => StatusCode::NOT_FOUND.into_response(),
    }
}

pub async fn get_user_servers(
    State(pool): State<MySqlPool>,
    Extension(user_id): Extension<i32>,
) -> impl IntoResponse {
    match server_service::get_user_servers(&pool, user_id).await {
        Ok(servers) => (
            StatusCode::OK, 
            Json(servers.into_iter().map(|(id_serv, name)| UserServer { id_serv, name }).collect::<Vec<_>>())
        ).into_response(),
        Err(_) => StatusCode::INTERNAL_SERVER_ERROR.into_response(),
    }
}

pub async fn get_user_role(
    State(pool): State<MySqlPool>,
    Extension(actor_id): Extension<i32>,
    Path((server_id, target_id)): Path<(i32, i32)>,
) -> impl IntoResponse {
    match server_service::get_user_role(&pool, actor_id, server_id, target_id).await {
        Ok(role) => (StatusCode::OK, Json(role)).into_response(),
        Err(ServiceError::NotServerMember) => StatusCode::FORBIDDEN.into_response(),
        Err(ServiceError::UserNotFound) => StatusCode::NOT_FOUND.into_response(),
        Err(_) => StatusCode::INTERNAL_SERVER_ERROR.into_response(),
    }
}