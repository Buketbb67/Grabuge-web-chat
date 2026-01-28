use axum::http::StatusCode;
use jsonwebtoken::{encode, Header, EncodingKey};
use serde::{Deserialize, Serialize};
use chrono::{Utc, Duration};

#[derive(Serialize, Deserialize, Debug)]
pub struct Claims {
    pub sub: String,
    pub iat: usize,
    pub exp: usize,
}

pub fn create(user_id: &str) -> Result<String, StatusCode> {
    let now = Utc::now();
    let iat = now.timestamp() as usize;
    
    let expires_in = Duration::hours(2);
    let exp = (now + expires_in).timestamp() as usize;

    let claim = Claims {
        sub: user_id.to_string(),
        exp,
        iat,
    };

    encode(
        &Header::default(),
        &claim,
        &EncodingKey::from_secret("secret".as_ref()),
    )
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)
}

pub fn is_valid() {
    
}