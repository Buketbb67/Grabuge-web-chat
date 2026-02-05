use sqlx::MySqlPool;
use crate::db::servers as db_servers;
use crate::db::invites as db_invites;
use crate::errors::ServiceError;

pub async fn create_server(pool: &MySqlPool, user_id: i32, name: String) -> Result<i32, ServiceError> {
    if name.trim().is_empty() { return Err(ServiceError::InvalidServerName); }
    db_servers::create_server_db(pool, user_id, name).await.map_err(|_| ServiceError::DatabaseError)
}

pub async fn join_server(pool: &MySqlPool, user_id: i32, code: String) -> Result<(), ServiceError> {
    let server_id = db_invites::get_server_id_from_invite(pool, &code)
        .await
        .map_err(|_| ServiceError::DatabaseError)?
        .ok_or(ServiceError::InvalidInviteCode)?;

    if db_servers::user_is_in_server(pool, user_id, server_id).await.map_err(|_| ServiceError::DatabaseError)? { 
        return Err(ServiceError::AlreadyMember); 
    }

    db_servers::join_server_db(pool, server_id, user_id).await.map_err(|_| ServiceError::DatabaseError)?;
    
    Ok(())
}

pub async fn leave_server(pool: &MySqlPool, user_id: i32, server_id: i32) -> Result<(), ServiceError> {
    if !db_servers::user_is_in_server(pool, user_id, server_id).await.map_err(|_| ServiceError::DatabaseError)? { return Err(ServiceError::NotMember); }
    if db_servers::user_is_owner(pool, user_id, server_id).await.map_err(|_| ServiceError::DatabaseError)? {
        if !db_servers::has_another_owner(pool, user_id, server_id).await.map_err(|_| ServiceError::DatabaseError)? {
            return Err(ServiceError::OwnerMustTransferOwnership);
        }
    }
    db_servers::leave_server_db(pool, server_id, user_id).await.map_err(|_| ServiceError::DatabaseError)?;
    Ok(())
}

pub async fn update_server(pool: &MySqlPool, user_id: i32, server_id: i32, name: String) -> Result<(), ServiceError> {
    if !db_servers::user_is_owner(pool, user_id, server_id).await.map_err(|_| ServiceError::DatabaseError)? { return Err(ServiceError::NotOwner); }
    db_servers::update_server_db(pool, server_id, name).await.map_err(|_| ServiceError::DatabaseError)?;
    Ok(())
}

pub async fn delete_server(pool: &MySqlPool, user_id: i32, server_id: i32) -> Result<(), ServiceError> {
    if !db_servers::user_is_owner(pool, user_id, server_id).await.map_err(|_| ServiceError::DatabaseError)? { return Err(ServiceError::NotOwner); }
    db_servers::delete_server_messages(pool, server_id).await.map_err(|_| ServiceError::DatabaseError)?;
    db_servers::delete_server_channels(pool, server_id).await.map_err(|_| ServiceError::DatabaseError)?;
    db_servers::delete_server_members(pool, server_id).await.map_err(|_| ServiceError::DatabaseError)?;
    db_servers::delete_server_db(pool, server_id).await.map_err(|_| ServiceError::DatabaseError)?;
    Ok(())
}

pub async fn get_server_details(pool: &MySqlPool, user_id: i32, server_id: i32) -> Result<(String, i64), ServiceError> {
    if !db_servers::user_is_in_server(pool, user_id, server_id).await.map_err(|_| ServiceError::DatabaseError)? {
        return Err(ServiceError::NotServerMember);
    }
    db_servers::get_server_details_db(pool, server_id).await.map_err(|_| ServiceError::ServerNotFound)
}

pub async fn list_members(pool: &MySqlPool, user_id: i32, server_id: i32) -> Result<Vec<(String, String)>, ServiceError> {
    if !db_servers::user_is_in_server(pool, user_id, server_id).await.map_err(|_| ServiceError::DatabaseError)? {
        return Err(ServiceError::NotServerMember);
    }
    db_servers::list_server_members_db(pool, server_id).await.map_err(|_| ServiceError::DatabaseError)
}

pub async fn get_user_servers(pool: &MySqlPool, user_id: i32) -> Result<Vec<(i32, String)>, ServiceError> {
    db_servers::get_servers_by_user(pool, user_id).await.map_err(|_| ServiceError::DatabaseError)
}

pub async fn get_user_role(
    pool: &MySqlPool,
    actor_id: i32,
    server_id: i32,
    target_user_id: i32
) -> Result<String, ServiceError> {
    if !db_servers::user_is_in_server(pool, actor_id, server_id).await.map_err(|_| ServiceError::DatabaseError)? {
        return Err(ServiceError::NotServerMember);
    }

    db_servers::get_user_role(pool, target_user_id, server_id)
        .await
        .map_err(|e| match e {
            sqlx::Error::RowNotFound => ServiceError::UserNotFound,
            _ => ServiceError::DatabaseError,
        })
}