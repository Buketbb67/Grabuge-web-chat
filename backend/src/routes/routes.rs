use axum::{
    routing::{get, post},
    Router,
    http::Method,
};
use tower_http::cors::{CorsLayer, Any};
use sqlx::MySqlPool;
use crate::db::auth;
use socketioxide::SocketIo;
use crate::api::web_socket as ws;
use crate::middleware::auth_middleware;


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
        .layer(layer)
        .layer(cors)
        .with_state(pool);
        
    (app, io)
}

fn auth_routes() -> Router<MySqlPool> {
    Router::new()
        .route("/register", post(auth::create_user))
        .route("/login", post(auth::login_user))
        .route("/servers", get(list_servers))
        .route_layer(from_fn(auth_middleware))
}
