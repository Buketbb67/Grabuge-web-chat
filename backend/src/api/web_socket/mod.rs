//! Module de gestion des WebSockets (Socket.IO).
//!
//! Ce module contient l'ensemble des handlers et des modèles de données
//! nécessaires au fonctionnement du chat temps réel de Grabuge.
//!
//! # Architecture
//! - `handlers.rs` : Contient la logique métier (rejoindre une room, envoyer un message).
//! - `models.rs` : Contient les structures de données (Payloads) sérialisables.

pub mod handlers;
pub mod models;
pub mod commands;

use socketioxide::extract::SocketRef;
pub use handlers::{on_join_channel, on_send_message, on_typing_start};

/// Point d'entrée principal pour les connexions WebSocket.
///
/// Cette fonction est appelée chaque fois qu'un nouveau client se connecte au Namespace `/`.
/// Elle se charge d'enregistrer les écouteurs d'événements (Event Listeners).
pub async fn on_connect(socket: SocketRef) {
    println!("CONNEXION: Nouveau client WS connecté : {}", socket.id);

    // Enregistrement des routes WebSocket
    socket.on("join_channel", on_join_channel);
    socket.on("send_message", on_send_message);
    socket.on("typing_start", on_typing_start);
}