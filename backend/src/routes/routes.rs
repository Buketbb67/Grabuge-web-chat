use axum::{
    routing::{get, post, delete, put},
    Router,
    http::Method,
};
use tower_http::cors::{CorsLayer, Any};
use sqlx::MySqlPool;
use socketioxide::{SocketIo, extract::SocketRef};
use crate::api::web_socket::{self as ws};
use crate::middleware::auth_middleware::auth_middleware;
use axum::middleware::from_fn;

use crate::handlers::{
    channel_handler,
    server_handler,
    message_handler,
    user_handler,
    auth_handler,
    invite_handler
};

pub fn create_routes(pool: MySqlPool) -> (Router, SocketIo) {
    let (layer, io) = SocketIo::new_layer();
    
    let pool_for_ws = pool.clone();

    io.ns("/", move |socket: SocketRef| {
        let pool_socket = pool_for_ws.clone();
        
        async move {
            socket.extensions.insert(pool_socket);
            
            ws::on_connect(socket).await;
        }
    });

    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods([Method::GET, Method::POST, Method::OPTIONS, Method::PUT, Method::DELETE])
        .allow_headers(Any);

    let app = Router::new()
        .route("/", get(|| async { "Grabuge API Running" }))
        .route("/me", get(user_handler::get_user_info).layer(from_fn(auth_middleware)))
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
        .route("/register", post(auth_handler::create_user))
        .route("/login", post(auth_handler::login_user))
}

fn server_routes() -> Router<MySqlPool> {
    Router::new()
        .route("/", post(server_handler::create_server))
        .route("/user", get(server_handler::get_user_servers))
        .route("/{server_id}", get(server_handler::get_server_details)) // Attention aux accolades
        .route("/{server_id}", delete(server_handler::delete_server))
        .route("/{server_id}", put(server_handler::update_server))
        .route("/{server_id}/members", get(server_handler::list_server_members))
        .route("/join", post(server_handler::join_server))
        .route("/{server_id}/leave", delete(server_handler::leave_server))
        .route("/{server_id}/channels", post(channel_handler::create_channel))
        .route("/{server_id}/channels", get(channel_handler::get_server_channels))
        .route("/{id}/members/{user_id}", get(server_handler::get_user_role))
        .route("/{id}/members/{user_id}", put(user_handler::update_member_role))
        .route("/{server_id}/invite", post(invite_handler::create_invite_code))
        .route_layer(from_fn(auth_middleware))
}

fn channel_routes() -> Router<MySqlPool> {
    Router::new()
        .route("/{id}", delete(channel_handler::delete_channel))
        .route("/{id}/messages", post(message_handler::send_message))
        .route("/{id}/messages", get(message_handler::get_channel_messages))
        .route("/{id}", get(channel_handler::get_channel_details))
        .route("/{id}", put(channel_handler::update_channel))
        .route_layer(from_fn(auth_middleware))
}

fn message_routes() -> Router<MySqlPool> {
    Router::new()
    .route("/{id}", delete(message_handler::delete_message))
    .route("/{id}", put(message_handler::update_message))
    .route_layer(from_fn(auth_middleware))
}