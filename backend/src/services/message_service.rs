use sqlx::MySqlPool;
use crate::db::messages as db_messages;
use crate::db::channels as db_channels;
use crate::db::servers as db_servers;
use crate::errors::ServiceError;
use chrono::{DateTime, Utc};

pub struct MessageInfo {
    pub id_message: i32,
    pub id_expeditor: i32,
    pub username: String,
    pub send_date: DateTime<Utc>,
    pub content: String,
}

pub async fn create_message(
    pool: &MySqlPool,
    user_id: i32,
    channel_id: i32,
    content: String,
) -> Result<i32, ServiceError> {
    if content.trim().is_empty() {
        return Err(ServiceError::InvalidMessageContent);
    }
    
    if !db_channels::channel_exists(pool, channel_id).await
        .map_err(|_| ServiceError::DatabaseError)? {
        return Err(ServiceError::ChannelNotFound);
    }
    
    if !db_channels::user_can_access_channel(pool, user_id, channel_id).await
        .map_err(|_| ServiceError::DatabaseError)? {
        return Err(ServiceError::NotChannelMember);
    }
    
    let message_id = db_messages::send_message_db(pool, user_id, channel_id, content).await
        .map_err(|_| ServiceError::DatabaseError)?;
    
    Ok(message_id as i32)
}

pub async fn delete_message(
    pool: &MySqlPool,
    user_id: i32,
    message_id: i32,
) -> Result<(), ServiceError> {
    let message_details = db_messages::get_message_details(pool, message_id).await
        .map_err(|_| ServiceError::DatabaseError)?;

    if message_details.is_empty() {
        return Err(ServiceError::MessageNotFound);
    }

    let message_author_id = message_details[0].1;

    if message_author_id == user_id {
        let rows = db_messages::delete_message_by_id_db(pool, message_id).await
            .map_err(|_| ServiceError::DatabaseError)?;
        if rows == 0 {
            return Err(ServiceError::MessageNotFound);
        }
        return Ok(());
    }

    let channel_id = db_messages::get_channel_id_by_message(pool, message_id).await
        .map_err(|_| ServiceError::DatabaseError)?;

    let server_id = db_channels::get_channel_server_id(pool, channel_id).await
        .map_err(|_| ServiceError::DatabaseError)?;

    let requester_role = db_servers::get_user_role(pool, user_id, server_id).await
        .map_err(|_| ServiceError::DatabaseError)?;

    let author_role = db_servers::get_user_role(pool, message_author_id, server_id).await
        .map_err(|_| ServiceError::DatabaseError)?;

    let can_delete = match requester_role.as_str() {
        "owner" => author_role != "owner",
        "admin" => author_role == "member",
        _ => false,
    };

    if !can_delete {
        return Err(ServiceError::Forbidden);
    }

    let rows = db_messages::delete_message_by_id_db(pool, message_id).await
        .map_err(|_| ServiceError::DatabaseError)?;

    if rows == 0 {
        return Err(ServiceError::MessageNotFound);
    }

    Ok(())
}

pub async fn get_channel_messages(
    pool: &MySqlPool,
    user_id: i32,
    channel_id: i32,
) -> Result<Vec<MessageInfo>, ServiceError> {
    if !db_channels::user_can_access_channel(pool, user_id, channel_id).await
        .map_err(|_| ServiceError::DatabaseError)? {
        return Err(ServiceError::NotChannelMember);
    }
    
    let messages = db_messages::get_channel_messages_db(pool, channel_id).await
        .map_err(|_| ServiceError::DatabaseError)?;
    
    Ok(messages
        .into_iter()
        .map(|(id, exp, user, msg, date)| MessageInfo {
            id_message: id,
            id_expeditor: exp,
            username: user,
            send_date: DateTime::from_naive_utc_and_offset(date, Utc),
            content: msg,
        })
        .collect::<Vec<_>>()
        .into_iter()
        .rev()
        .collect())
}

pub async fn update_message(
    pool: &MySqlPool,
    message_id: i32,
    message: String,
    user_id: i32
) -> Result<(), ServiceError> {
    let message_details = db_messages::get_message_details(pool, message_id).await;
    if message_details.unwrap()[0].1== user_id{
        let rows = db_messages::update_message_db(pool, message_id, message).await
        .map_err(|_| ServiceError::DatabaseError)?;
    
    if rows == 0 {
        return Err(ServiceError::MessageNotFound);
    }
    }
    Ok(())
}