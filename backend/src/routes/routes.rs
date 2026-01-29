use axum::{
    routing::{get, post, delete, put},
    Router,
    http::Method,
};
use tower_http::cors::{CorsLayer, Any};
use sqlx::MySqlPool;
use crate::db::*;
use socketioxide::SocketIo;
use crate::api::web_socket as ws;

pub fn create_routes(pool: MySqlPool) -> (Router, SocketIo) {
    let (layer, io) = SocketIo::new_layer();
    io.ns("/", ws::on_connect);

    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods([Method::GET, Method::POST, Method::OPTIONS])
        .allow_headers(Any);

    let app = Router::new()
        .route("/", get(|| async { "Grabuge API Running" }))
        .nest("/auth", auth_routes())
        .nest("/servers", server_routes())
        .nest("/channels", channel_routes())
        .nest("/messages", message_routes())
        .layer(layer)
        .layer(cors)
        .with_state(pool);
        
    (app, io)
}

fn auth_routes() -> Router<MySqlPool> {
    Router::new()
        .route("/register", post(auth::create_user))
        .route("/login", post(auth::login_user))
}

fn server_routes() -> Router<MySqlPool> {
    Router::new()
        .route("/", post(servers::create_server))
        .route("/user/{id}", get(servers::get_user_servers))
        .route("/{id}", delete(servers::delete_server))
        .route("/{id}/join", post(servers::join_server))
        .route("/members/{server_id}/leave", delete(servers::leave_server))

        // Channels 
        .route("/{server_id}/channels", post(channels::create_channel))
        .route("/{server_id}/channels", get(channels::get_server_channels))

        // Members
        .route("/{id}/members/{user_id}", put(user::update_member_role))
        // Manquant: List server members (GET /servers/{id}/members)
}

fn channel_routes() -> Router<MySqlPool> {
    Router::new()
    .route("/{id}", delete(channels::delete_channel))

    // Messages
    .route("/{id}/messages", post(messages::send_message))
    .route("/{id}/messages", get(messages::get_channel_messages))

    // Manquant: Update channel (PUT /channels/{id}), 
    // Get channel details (GET /channels/{id})
}

fn message_routes() -> Router<MySqlPool> {
    Router::new()
    .route("/{id}", delete(messages::delete_message))
}
