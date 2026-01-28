mod utils;
mod db;
mod routes;

use axum;
use sqlx::mysql::MySqlPoolOptions;
mod api;

use axum::routing::get;
use std::net::SocketAddr;

use socketioxide::SocketIo;
use crate::api::web_socket as ws;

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

    let app = routes::routes::create_routes(pool);

    let port: u16 = std::env::var("PORT")
        .unwrap_or_else(|_| "3000".to_string())
        .parse()
        .expect("Failed to parse PORT");

    let address = SocketAddr::from(([0, 0, 0, 0, 0, 0, 0, 0], port));
    let listener = tokio::net::TcpListener::bind(&address).await.unwrap();

    // Socket.IO setup
    let (layer, io) = SocketIo::new_layer();
    io.ns("/", ws::on_connect);
    let app = axum::Router::new()
        .route("/", get(|| async { "Grabuge API is running" }))
        .layer(layer);

    axum::serve(listener, app).await.unwrap();
}