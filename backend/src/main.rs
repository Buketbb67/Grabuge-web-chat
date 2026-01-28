mod utils;
mod routes;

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
        .route("/register", post(routes::auth::create_user))
        .route("/login", post(routes::auth::login_user))
}

async fn root() -> &'static str {
    "test"
}