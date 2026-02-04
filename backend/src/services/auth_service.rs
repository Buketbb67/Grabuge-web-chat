use crate::db::auth as db_auth;
use crate::errors::ServiceError;
use crate::utils::jwt;
use bcrypt::{hash, verify, DEFAULT_COST};
use sqlx::MySqlPool;

pub struct AuthResult {
    pub token: String,
    pub user_id: i32,
}

pub async fn register(
    pool: &MySqlPool,
    username: String,
    email: String,
    password: String,
) -> Result<i32, ServiceError> {
    if password.len() < 8 {
        return Err(ServiceError::PasswordTooShort);
    }

    if !password.chars().any(|c| c.is_lowercase()) 
        || !password.chars().any(|c| c.is_uppercase()) 
    {
        return Err(ServiceError::InvalidPassword);
    }

    if !password.chars().any(|c| !c.is_alphanumeric()) {
        return Err(ServiceError::PasswordNeedsSpecialChar);
    }

    if db_auth::email_exists(pool, &email).await.map_err(|_| ServiceError::DatabaseError)? {
        return Err(ServiceError::AlreadyExists);
    }

    let hashed_password = hash(password, DEFAULT_COST).map_err(|_| ServiceError::HashError)?;

    let user_id = db_auth::create_user_db(pool, username, email, hashed_password)
        .await
        .map_err(|_| ServiceError::DatabaseError)?;

    Ok(user_id as i32)
}

pub async fn login(
    pool: &MySqlPool,
    email: String,
    password: String,
) -> Result<AuthResult, ServiceError> {
    let user_data = db_auth::login_user_db(pool, email)
        .await
        .map_err(|_| ServiceError::DatabaseError)?
        .ok_or(ServiceError::InvalidCredentials)?;

    let (user_id, password_hash) = user_data;

    let is_valid = verify(password, &password_hash).unwrap_or(false);
    if !is_valid {
        return Err(ServiceError::InvalidCredentials);
    }

    let token = jwt::create(&user_id.to_string()).map_err(|_| ServiceError::JwtError)?;

    Ok(AuthResult { token, user_id })
}