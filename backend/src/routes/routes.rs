use axum::{
    routing::{get, post},
    Router,
};
use sqlx::MySqlPool;
use crate::db::auth;

pub fn create_routes(pool: MySqlPool) -> Router {
    Router::new()
        .route("/", get(root))
        .nest("/auth", auth_routes())
        .with_state(pool)
}

fn auth_routes() -> Router<MySqlPool> {
    Router::new()
        .route("/register", post(auth::create_user))
        .route("/login", post(auth::login_user))
}

async fn root() -> &'static str {
    "test"
}