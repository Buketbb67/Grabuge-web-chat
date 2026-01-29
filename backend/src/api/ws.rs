use socketioxide::extract::{SocketRef, Data};
use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Debug, Deserialize)]
pub struct JoinChannelPayload {
    pub channel_id: i32,
}

#[derive(Debug, Deserialize)]
pub struct MessagePayload {
    pub channel_id: i32,
    pub content: String,
    // TODO: Récupérer l'user_id via le token de session du socket
}

#[derive(Debug, Serialize)]
pub struct MessageResponse {
    pub id: String,
    pub content: String,
    pub created_at: String,
    pub user_id: i32,
}
pub struct JoinChannelPayload {
    pub channel_id: i32,
}

#[derive(Debug, Deserialize)]
pub struct MessagePayload {
    pub channel_id: i32,
    pub content: String,
}

#[derive(Debug, Serialize)]
pub struct MessageResponse {
    // ID temporaire ou UUID
    pub id: String, 
    pub content: String,
    pub created_at: String,
    // Mock pour l'instant
    pub user_id: i32, 
}


// Quand un user se connecte
pub async fn on_connect(socket: SocketRef) {
    println!("Nouvelle connexion WS : {}", socket.id);

    // On attache les event listeners spécifiques à ce socket
    socket.on("join_channel", on_join_channel);
    socket.on("send_message", on_send_message);
    socket.on("typing_start", on_typing_start);
}

// Handler: Rejoindre un salon (Room)
async fn on_join_channel(socket: SocketRef, Data(data): Data<JoinChannelPayload>) {
    let room_name = format!("channel_{}", data.channel_id);
    
    // Le socket rejoint la room Socket.IO
    let _ = socket.join(&room_name);
    
    println!("Socket {} a rejoint la room {}", socket.id, room_name);
}

// Handler: Envoyer un message
async fn on_send_message(socket: SocketRef, Data(data): Data<MessagePayload>) {
    let room_name = format!("channel_{}", data.channel_id);
    
    // ICI : Normalement tu appelles le code de ton collègue pour sauver en DB [cite: 24]
    // let msg = db::save_message(...).await;

    // Pour l'instant on mock la réponse
    let response = MessageResponse {
        id: "123".to_string(),
        content: data.content,
        created_at: "2023-10-27T10:00:00Z".to_string(),
        // TODO: Remplacer par le vrai user
        user_id: 1, 
    };

    // On diffuse à TOUT LE MONDE dans la room sauf l'expéditeur (broadcast)
    // Ou à tout le monde inclus l'expéditeur (emit)
    let _ = socket.within(&room_name).emit("new_message", &response);
}

// Handler: Typing (Bonus UX) 
async fn on_typing_start(socket: SocketRef, Data(data): Data<JoinChannelPayload>) {
    let room_name = format!("channel_{}", data.channel_id);
    // On prévient les autres que "Quelqu'un écrit..."
    let _ = socket.within(&room_name).broadcast().emit("user_typing", &data.channel_id);
}
