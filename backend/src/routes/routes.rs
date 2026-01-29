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
use axum::middleware::from_fn;


pub fn create_routes(pool: MySqlPool) -> (Router, SocketIo) {
    let (layer, io) = SocketIo::new_layer();
    io.ns("/", ws::on_connect);

    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods([Method::GET, Method::POST, Method::OPTIONS])
        .allow_headers(Any);
    
    let app = Router::new()
        .route("/", get(|| async { "test" }))
        .nest("/auth", auth_routes()) /// routes publiques
        .nest("/api", server_routes()) /// routes sécurisées
        .layer(layer) /// layer pour socket io 
        .layer(cors)  
        .with_state(pool); /// passer le pool à toutes les routes 
    (app, io)
}

fn auth_routes() -> Router<MySqlPool> {
    Router::new()
        .route("/register", post(auth::create_user))
        .route("/login", post(auth::login_user))
}

/// routes securisées qui nécessitent un JWT
fn server_routes () ->Router<MysqlPool> {
    Router::new()
        .route("/servers", get(list_servers))
        .route("/servers/:id", get(get_server))
        .route_layer(from_fn(auth_middleware))
}

