use socketioxide::extract::{SocketRef, Data};
use super::models::{JoinChannelPayload, MessagePayload, MessageResponse};
use super::commands;

/// Gère l'événement `join_channel`.
///
/// Permet à un socket de s'abonner aux événements d'une Room spécifique.
pub async fn on_join_channel(socket: SocketRef, Data(data): Data<JoinChannelPayload>) {
    let room_name = format!("channel_{}", data.channel_id);
    let _ = socket.join(room_name.clone());
    println!("INFO: Socket {} a rejoint la room {}", socket.id, room_name);
}

/// Gère l'envoi et la diffusion d'un message.
///
/// Si le message commence par '/', il est également traité comme une commande potentielle
/// de manière asynchrone pour ne pas bloquer le serveur.
pub async fn on_send_message(socket: SocketRef, Data(data): Data<MessagePayload>) {
    let room_name = format!("channel_{}", data.channel_id);

    // 1. Diffusion immédiate du message de l'utilisateur aux autres membres
    let user_response = MessageResponse {
        id: "uuid-temp".to_string(), // À remplacer par un vrai UUID
        content: data.content.clone(),
        created_at: chrono::Utc::now().to_rfc3339(),
        user_id: 1, // À remplacer par l'ID réel de l'utilisateur (via token)
    };

    if let Err(e) = socket.within(room_name.clone()).emit("new_message", &user_response).await {
        println!("ERREUR: Echec diffusion message utilisateur : {:?}", e);
    }

    // 2. Vérification et exécution des commandes (Bot)
    if data.content.starts_with('/') {
        let room_target = room_name.clone();
        let socket_clone = socket.clone();
        let command_text = data.content.clone();

        // Exécution dans une tâche verte (green thread) pour le non-bloquant
        tokio::spawn(async move {
            if let Some(bot_reply) = commands::dispatch(&command_text).await {
                
                let bot_response = MessageResponse {
                    id: "bot-reply-uuid".to_string(),
                    content: bot_reply,
                    created_at: chrono::Utc::now().to_rfc3339(),
                    user_id: 0, // ID 0 réservé au Bot
                };

                if let Err(e) = socket_clone.within(room_target).emit("new_message", &bot_response).await {
                    println!("ERREUR: Echec envoi reponse bot : {:?}", e);
                }
            }
        });
    }
}

/// Gère l'événement `typing_start`.
pub async fn on_typing_start(socket: SocketRef, Data(data): Data<JoinChannelPayload>) {
    let room_name = format!("channel_{}", data.channel_id);
    let _ = socket.within(room_name).broadcast().emit("user_typing", &data.channel_id).await;
}