mod utils;
mod db;

use axum::{
    routing::{get, post}, // Ajout de post pour le login/register
    Router,
};
use sqlx::mysql::MySqlPoolOptions;
use std::net::SocketAddr;

#[tokio::main]
async fn main() {
    dotenvy::dotenv().ok();

    let database_url = std::env::var("DATABASE_URL")
        .expect("DATABASE_URL must be set in .env");

    let pool = MySqlPoolOptions::new()
        .max_connections(5)
        .connect(&database_url)
        .await
        .expect("Failed to connect to MySQL");

    let app = Router::new()
        .route("/", get(root))
        .nest("/auth", auth_routes()) 
        .with_state(pool);

    let port: u16 = std::env::var("PORT")
        .unwrap_or_else(|_| "3000".to_string())
        .parse()
        .expect("Failed to parse PORT");

    let address = SocketAddr::from(([0, 0, 0, 0, 0, 0, 0, 0], port));
    let listener = tokio::net::TcpListener::bind(&address).await.unwrap();

    axum::serve(listener, app).await.unwrap();
}

fn auth_routes() -> Router<sqlx::MySqlPool> {
    Router::new()
        .route("/register", post(db::auth::create_user))
        .route("/login", post(db::auth::login_user))
        //.route("/servers", get(db::servers::create_server))
}

async fn root() -> &'static str {
    "test"
}