use axum::{
    routing::{get, post},
    Router,
};
use sqlx::MySqlPool;
use crate::db::auth;
use socketioxide::SocketIo;
use crate::api::web_socket as ws;



pub fn create_routes(pool: MySqlPool) -> (Router, SocketIo) {
    let (layer, io) = SocketIo::new_layer();
    io.ns("/", ws::on_connect);

    let app = Router::new()
        .route("/", get(|| async { "test" }))
        .nest("/auth", auth_routes())
        .layer(layer)
        .with_state(pool);
    (app, io)
}

fn auth_routes() -> Router<MySqlPool> {
    Router::new()
        .route("/register", post(auth::create_user))
        .route("/login", post(auth::login_user))
}
