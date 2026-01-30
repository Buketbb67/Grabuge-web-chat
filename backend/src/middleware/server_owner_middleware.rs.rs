use axum::{
    body::Body,
    extract::Path,
    http::{Request, StatusCode},
    middleware::Next,
    response::Response,
};

use crate::db;
use uuid::Uuid;

pub async fn server_owner_middleware(
    
){

}