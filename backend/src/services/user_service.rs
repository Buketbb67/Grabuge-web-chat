use sqlx::MySqlPool;
use crate::db::user as db_users;
use crate::db::servers as db_servers;
use crate::errors::ServiceError;

pub struct UserInfo {
    pub username: String,
    pub email: String,
    pub status: String,
    pub servers: Vec<(i32, String)>,
}

pub async fn get_user_info(pool: &MySqlPool, user_id: i32) -> Result<UserInfo, ServiceError> {
    if !db_users::user_exists(pool, user_id).await.map_err(|_| ServiceError::DatabaseError)? {
        return Err(ServiceError::UserNotFound);
    }

    let user = db_users::get_user_session_db(pool, user_id).await.map_err(|_| ServiceError::DatabaseError)?;
    let servers = db_servers::get_servers_by_user(pool, user_id).await.map_err(|_| ServiceError::DatabaseError)?;

    Ok(UserInfo {
        username: user.username,
        email: user.email,
        status: user.statut.unwrap_or_else(|| "offline".to_string()),
        servers,
    })
}

pub async fn change_user_role(
    pool: &MySqlPool,
    actor_id: i32,
    target_user_id: i32,
    server_id: i32,
    new_role: &str,
) -> Result<(), ServiceError> {
    if !db_servers::user_is_in_server(pool, actor_id, server_id).await.map_err(|_| ServiceError::DatabaseError)? ||
       !db_servers::user_is_in_server(pool, target_user_id, server_id).await.map_err(|_| ServiceError::DatabaseError)? {
        return Err(ServiceError::NotServerMember);
    }

    let actor_role = db_servers::get_user_role(pool, actor_id, server_id).await.map_err(|_| ServiceError::DatabaseError)?;
    let target_role = db_servers::get_user_role(pool, target_user_id, server_id).await.map_err(|_| ServiceError::DatabaseError)?;

    let new_role_upper = new_role.to_uppercase();

    match target_role.to_uppercase().as_str() {
        "OWNER" => {
            if new_role_upper != "OWNER" {
                let has_other = db_servers::has_another_owner(pool, target_user_id, server_id).await.map_err(|_| ServiceError::DatabaseError)?;
                if !has_other { return Err(ServiceError::OwnerMustTransferOwnership); }
            }
            if actor_role != "OWNER" { return Err(ServiceError::NotOwner); }
        },
        "ADMIN" => {
            if actor_role != "OWNER" { return Err(ServiceError::NotOwner); }
        },
        "MEMBER" => {
            if actor_role != "OWNER" && actor_role != "ADMIN" { return Err(ServiceError::NotOwner); }
            if new_role_upper == "OWNER" && actor_role != "OWNER" { return Err(ServiceError::Forbidden); }
        },
        _ => return Err(ServiceError::InvalidRole),
    }

    db_users::update_member_role_in_db(pool, server_id, target_user_id, new_role).await.map_err(|_| ServiceError::DatabaseError)?;
    Ok(())
}