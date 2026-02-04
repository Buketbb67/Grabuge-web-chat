use socketioxide::extract::{SocketRef, Data};
use super::models::{JoinChannelPayload, MessagePayload, MessageResponse};
use super::commands;
use super::UserData; // On utilise la struct définie dans mod.rs

/// Gère l'événement `join_channel`.
pub async fn on_join_channel(socket: SocketRef, Data(data): Data<JoinChannelPayload>) {
    // Récupération de l'identité sans revalider le token ni appeler la DB
    let user = match socket.extensions.get::<UserData>() {
        Some(u) => u,
        None => return, // Connexion non authentifiée (ne devrait pas arriver)
    };

    let room_name = format!("channel_{}", data.channel_id);
    let _ = socket.join(room_name.clone());
    
    println!("INFO: {} a rejoint {}", user.username, room_name);
}

/// Gère l'envoi d'un message.
pub async fn on_send_message(socket: SocketRef, Data(data): Data<MessagePayload>) {
    let user = match socket.extensions.get::<UserData>() {
        Some(u) => u,
        None => return,
    };

    let room_name = format!("channel_{}", data.channel_id);

    // 1. Broadcast utilisateur
    let user_response = MessageResponse {
        id: uuid::Uuid::new_v4().to_string(),
        content: data.content.clone(),
        created_at: chrono::Utc::now().to_rfc3339(),
        user_id: user.id,
        username: user.username.clone(),
    };

    if let Err(e) = socket.within(room_name.clone()).emit("new_message", &user_response).await {
        println!("WS ERREUR Broadcast: {:?}", e);
    }

    // 2. Gestion du Bot
    if data.content.starts_with('/') {
        let room_target = room_name.clone();
        let socket_clone = socket.clone();
        let command_text = data.content.clone();

        tokio::spawn(async move {
            if let Some(bot_reply) = commands::dispatch(&command_text).await {
                
                let bot_response = MessageResponse {
                    id: uuid::Uuid::new_v4().to_string(),
                    content: bot_reply,
                    created_at: chrono::Utc::now().to_rfc3339(),
                    user_id: 0,
                    username: "GRABUGE_AI".to_string(),
                };

                let _ = socket_clone.within(room_target).emit("new_message", &bot_response).await;
            }
        });
    }
}

/// Gère l'événement `typing_start`.
pub async fn on_typing_start(socket: SocketRef, Data(data): Data<JoinChannelPayload>) {
    let room_name = format!("channel_{}", data.channel_id);
    let _ = socket.within(room_name).broadcast().emit("user_typing", &data.channel_id).await;
}