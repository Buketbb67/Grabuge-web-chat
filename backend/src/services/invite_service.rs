use sqlx::MySqlPool;
use crate::db::invites as db_invites;
use crate::db::servers as db_servers;
use crate::errors::ServiceError;
use nanoid::nanoid;

pub async fn create_invite_code(
    pool: &MySqlPool,
    user_id: i32,
    server_id: i32,
) -> Result<String, ServiceError> { // On renvoie String
    if !db_servers::server_exists(pool, server_id).await.map_err(|_| ServiceError::DatabaseError)? { 
        return Err(ServiceError::ServerNotFound); 
    }
    
    let role = db_servers::get_user_role(pool, user_id, server_id)
        .await
        .map_err(|_| ServiceError::DatabaseError)?;
        
    if role != "owner" && role != "admin" {
        return Err(ServiceError::Unauthorized);
    }

    let code = nanoid!(10);
    db_invites::create_invite_code_db(pool, server_id, code).await.map_err(|_| ServiceError::DatabaseError)
}