//! Module de gestion des WebSockets (Socket.IO).

pub mod handlers;
pub mod models;
pub mod commands;

use socketioxide::extract::SocketRef;
use crate::utils::jwt;
use sqlx::MySqlPool;

pub use handlers::{on_join_channel, on_send_message, on_typing_start};

#[derive(Clone, Debug)]
pub struct UserData {
    pub id: i32,
    pub username: String,
}

pub async fn on_connect(socket: SocketRef) {
    // 1. Extraction du token UNIQUEMENT via Query Params (plus robuste que handshake.auth)
    // Cela contourne l'erreur "no field handshake"
    let token = socket.req_parts().uri.query()
        .and_then(|q| q.split("token=").nth(1))
        .and_then(|s| s.split('&').next());

    let token_str = match token {
        Some(t) => t,
        None => {
            println!("WS: Rejet connexion (Token manquant) - Socket {}", socket.id);
            let _ = socket.disconnect();
            return;
        }
    };

    // 2. Validation JWT
    let user_id_str = match jwt::is_valid(token_str) {
        Ok(id) => id,
        Err(_) => {
            println!("WS: Rejet connexion (Token invalide) - Socket {}", socket.id);
            let _ = socket.disconnect();
            return;
        }
    };

    let user_id = match user_id_str.parse::<i32>() {
        Ok(id) => id,
        Err(_) => {
            let _ = socket.disconnect();
            return;
        }
    };

    // 3. Récupération du Pool SQL
    // Note: On clone le pool pour avoir une instance locale, mais SQLx gère ça très bien (c'est un Arc interne)
    let pool = match socket.extensions.get::<MySqlPool>() {
        Some(p) => p.clone(), 
        None => {
            eprintln!("WS CRITICAL: MySqlPool introuvable !");
            let _ = socket.disconnect();
            return;
        }
    };

    // 4. Récupération du Username (CORRECTION SQLX ICI)
    // On passe '&pool' (référence) et non 'pool' directement
    let username = sqlx::query!("SELECT username FROM users WHERE ID_users = ?", user_id)
        .fetch_optional(&pool) // <--- AJOUT DU '&' ICI
        .await
        .ok()
        .flatten()
        .map(|r| r.username)
        .unwrap_or_else(|| format!("User_{}", user_id));

    // 5. Stockage session
    socket.extensions.insert(UserData {
        id: user_id,
        username,
    });

    println!("WS: Connexion acceptée pour User {} (Socket {})", user_id, socket.id);

    // Enregistrement
    socket.on("join_channel", on_join_channel);
    socket.on("send_message", on_send_message);
    socket.on("typing_start", on_typing_start);
}