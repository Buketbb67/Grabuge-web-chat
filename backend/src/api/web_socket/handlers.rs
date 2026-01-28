use socketioxide::extract::{SocketRef, Data};
use super::models::{JoinChannelPayload, MessagePayload, MessageResponse};

/// Gère l'événement `join_channel`.
///
/// Permet à un socket de s'abonner aux événements d'une "Room" Socket.IO spécifique.
///
/// # Arguments
///
/// * `socket` - Référence vers la connexion du client (permet d'accéder à son ID, session, etc.).
/// * `data` - Les données envoyées par le client (`channel_id`).
///
/// # Exemple de flux
/// 1. Le client émet `join_channel` avec `{ channel_id: 1 }`.
/// 2. Le serveur ajoute le socket à la room `channel_1`.
/// 3. Le serveur loggue l'action.
pub async fn on_join_channel(socket: SocketRef, Data(data): Data<JoinChannelPayload>) {
    let room_name = format!("channel_{}", data.channel_id);
    
    // On rejoint la room pour recevoir les futurs messages de ce salon
    let _ = socket.join(room_name.clone());
    
    println!("INFO: Socket {} a rejoint la room {}", socket.id, room_name);
}

/// Gère l'envoi et la diffusion d'un message (`send_message`).
///
/// Cette fonction doit persister le message en base de données avant de le diffuser
/// aux autres membres du canal.
///
/// # Arguments
/// * `socket` - L'émetteur du message.
/// * `data` - Contenu du message et ID du canal cible.
pub async fn on_send_message(socket: SocketRef, Data(data): Data<MessagePayload>) {
    let room_name = format!("channel_{}", data.channel_id);

    // TODO: Implémenter la persistance des données ici (MySQL) [cite: 24]
    // let saved_msg = repo::message::create(...).await;
    
    // Mock de la réponse DB
    let response = MessageResponse {
        id: "uuid-temp-123".to_string(),
        content: data.content, // Move de la string
        created_at: chrono::Utc::now().to_rfc3339(), 
        user_id: 1, // Devra être récupéré via `socket.extensions` (Auth)
    };

    // Diffusion à tous les sockets de la room (y compris l'émetteur pour confirmation)
    // On passe `&response` par référence pour éviter une copie inutile.
    if let Err(e) = socket.within(room_name).emit("new_message", &response).await {
        println!("ERREUR: Impossible de diffuser le message : {:?}", e);
    }
}

/// Gère l'indicateur de frappe (`typing_start`).
///
/// Diffuse un événement `user_typing` à tous les autres membres du canal,
/// sauf à l'émetteur lui-même (Broadcast).
pub async fn on_typing_start(socket: SocketRef, Data(data): Data<JoinChannelPayload>) {
    let room_name = format!("channel_{}", data.channel_id);
    
    // Broadcast standard : tout le monde sauf moi
    let _ = socket.within(room_name).broadcast().emit("user_typing", &data.channel_id).await;
}