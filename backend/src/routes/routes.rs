use axum::{
    routing::{get, post, delete, put},
    Router,
    http::Method,
};
use tower_http::cors::{CorsLayer, Any};
use sqlx::MySqlPool;
use socketioxide::{SocketIo, extract::SocketRef};
use crate::api::web_socket::{self as ws};
use crate::db::*;
use crate::middleware::auth_middleware::auth_middleware;
use axum::middleware::from_fn;


pub fn create_routes(pool: MySqlPool) -> (Router, SocketIo) {
    let (layer, io) = SocketIo::new_layer();
    let pool_clone = pool.clone();

    io.ns("/", move |socket: SocketRef| {
        let pool_for_socket = pool_clone.clone();
        async move {
            socket.extensions.insert(pool_for_socket);
            ws::on_connect(socket).await;
        }
    });

    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods([Method::GET, Method::POST, Method::OPTIONS, Method::PUT, Method::DELETE])
        .allow_headers(Any);

    let app = Router::new()
        .route("/", get(|| async { "Grabuge API Running" }))
        .route("/me", get(user::get_user_info).layer(from_fn(auth_middleware)))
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
        .route("/{server_id}", get(servers::get_server_details))
        .route("/{server_id}", delete(servers::delete_server))
        .route("/{server_id}", put(servers::update_server))
        .route("/{server_id}/members", get(servers::list_server_members))
        .route("/{id}/join", post(servers::join_server))
        .route("/members/{server_id}/leave", delete(servers::leave_server))
        .route("/{server_id}/channels", post(channels::create_channel))
        .route("/{server_id}/channels", get(channels::get_server_channels))
        .route("/{id}/members/{user_id}", put(user::update_member_role))
        .route_layer(from_fn(auth_middleware))
}

fn channel_routes() -> Router<MySqlPool> {
    Router::new()
        .route("/{id}", delete(channels::delete_channel))
        .route("/{id}/messages", post(messages::send_message))
        .route("/{id}/messages", get(messages::get_channel_messages))
        .route("/{id}", get(channels::get_channel_details))
        .route("/{id}", put(channels::update_channel))
        .route_layer(from_fn(auth_middleware))
}

fn message_routes() -> Router<MySqlPool> {
    Router::new()
        .route("/{id}", delete(messages::delete_message))
        .route_layer(from_fn(auth_middleware))
}