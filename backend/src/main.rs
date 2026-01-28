mod utils;
mod api;

use axum::routing::get;
use std::net::SocketAddr;

use socketioxide::SocketIo;
use crate::api::web_socket as ws;

#[tokio::main]
async fn main() {
    dotenvy::dotenv().ok();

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