use sqlx::MySqlPool;
use crate::db::channels as channel_db;
use crate::db::servers as db_servers;
use crate::errors::ServiceError;

pub async fn create_channel(pool: &MySqlPool, user_id: i32, server_id: i32, name: String) -> Result<i32, ServiceError> {
    if name.trim().is_empty() { return Err(ServiceError::InvalidChannelName); }

    let role = db_servers::get_user_role(pool, user_id, server_id).await.map_err(|_| ServiceError::DatabaseError)?;
    if role != "owner" && role != "admin" {
        return Err(ServiceError::Unauthorized);
    }

    let id = channel_db::create_channel_db(pool, name, server_id).await.map_err(|_| ServiceError::DatabaseError)?;
    Ok(id as i32)
}

pub async fn delete_channel(pool: &MySqlPool, user_id: i32, channel_id: i32) -> Result<(), ServiceError> {
    let server_id = channel_db::get_channel_server_id(pool, channel_id).await.map_err(|_| ServiceError::ChannelNotFound)?;
    
    let role = db_servers::get_user_role(pool, user_id, server_id).await.map_err(|_| ServiceError::DatabaseError)?;
    if role != "owner" && role != "admin" {
        return Err(ServiceError::Unauthorized);
    }

    let rows = channel_db::delete_channel_db(pool, channel_id).await.map_err(|_| ServiceError::DatabaseError)?;
    if rows == 0 { return Err(ServiceError::ChannelNotFound); }
    Ok(())
}

pub async fn update_channel(pool: &MySqlPool, user_id: i32, channel_id: i32, name: String) -> Result<(), ServiceError> {
    if name.trim().is_empty() { return Err(ServiceError::InvalidChannelName); }
    let server_id = channel_db::get_channel_server_id(pool, channel_id).await.map_err(|_| ServiceError::ChannelNotFound)?;
    
    let role = db_servers::get_user_role(pool, user_id, server_id).await.map_err(|_| ServiceError::DatabaseError)?;
    if role != "owner" && role != "admin" {
        return Err(ServiceError::Unauthorized);
    }

    let rows = channel_db::update_channel_db(pool, channel_id, name).await.map_err(|_| ServiceError::DatabaseError)?;
    if rows == 0 { return Err(ServiceError::ChannelNotFound); }
    Ok(())
}

pub async fn get_server_channels(
    pool: &MySqlPool, 
    user_id: i32, 
    server_id: i32
) -> Result<Vec<(i32, String)>, ServiceError> {
    // Vérification : l'utilisateur est-il membre du serveur ?
    let is_member = db_servers::user_is_in_server(pool, user_id, server_id)
        .await
        .map_err(|_| ServiceError::DatabaseError)?;

    if !is_member {
        return Err(ServiceError::NotServerMember);
    }

    channel_db::get_server_channels_db(pool, server_id).await.map_err(|_| ServiceError::DatabaseError)
}

pub async fn get_channel_details(pool: &MySqlPool, user_id: i32, channel_id: i32) -> Result<(String, i64), ServiceError> {
    if !channel_db::user_can_access_channel(pool, user_id, channel_id).await.map_err(|_| ServiceError::DatabaseError)? {
        return Err(ServiceError::Forbidden);
    }
    channel_db::get_channel_details_db(pool, channel_id).await.map_err(|_| ServiceError::ChannelNotFound)
}