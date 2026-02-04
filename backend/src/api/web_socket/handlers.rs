use socketioxide::extract::{SocketRef, Data};
use sqlx::MySqlPool;
use super::models::{JoinChannelPayload, MessagePayload, MessageResponse};
use super::commands;
use super::UserData;

use crate::db::messages as db_messages; 

pub async fn on_join_channel(socket: SocketRef, Data(data): Data<JoinChannelPayload>) {
    let user = match socket.extensions.get::<UserData>() {
        Some(u) => u,
        None => return,
    };

    let room_name = format!("channel_{}", data.channel_id);
    let _ = socket.join(room_name.clone());
    
    println!("INFO: {} a rejoint {}", user.username, room_name);
}

pub async fn on_send_message(socket: SocketRef, Data(data): Data<MessagePayload>) {
    let user = match socket.extensions.get::<UserData>() {
        Some(u) => u,
        None => return,
    };

    let pool = match socket.extensions.get::<MySqlPool>() {
        Some(p) => p,
        None => {
            eprintln!("WS ERREUR: Pas de connexion DB !");
            return;
        }
    };

    // --- MODIFICATION ICI ---
    // Au lieu de l'INSERT manuel, on appelle ta fonction DB existante
    // Elle renvoie probablement l'ID du message créé (ou struct contenant l'ID)
    let message_id = match db_messages::send_message_db(
        &pool, 
        user.id, 
        data.channel_id, 
        data.content.clone()
    ).await {
        Ok(id) => id.to_string(), // On convertit l'ID (i32/i64) en String pour le JSON
        Err(e) => {
            eprintln!("WS ERREUR SAVE DB: {:?}", e);
            return; // On arrête si ça plante
        }
    };

    let room_name = format!("channel_{}", data.channel_id);

    // Broadcast avec le VRAI ID récupéré
    let user_response = MessageResponse {
        id: message_id, 
        content: data.content.clone(),
        created_at: chrono::Utc::now().to_rfc3339(),
        user_id: user.id,
        username: user.username.clone(),
    };

    if let Err(e) = socket.within(room_name.clone()).emit("new_message", &user_response).await {
        println!("WS ERREUR Broadcast: {:?}", e);
    }

    // Gestion du Bot (inchangé)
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

pub async fn on_typing_start(socket: SocketRef, Data(data): Data<JoinChannelPayload>) {
    let room_name = format!("channel_{}", data.channel_id);
    let _ = socket.within(room_name).broadcast().emit("user_typing", &data.channel_id).await;
}