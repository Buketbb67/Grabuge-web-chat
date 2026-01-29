use serde::{Deserialize, Serialize};

/// Payload reçu lorsqu'un utilisateur rejoint un canal.
#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct JoinChannelPayload {
    pub channel_id: i32,
}

/// Payload reçu lorsqu'un utilisateur envoie un message.
#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct MessagePayload {
    pub content: String,
    pub channel_id: i32,
}

/// Structure de réponse envoyée aux clients pour afficher un message.
#[derive(Debug, Serialize, Clone)]
pub struct MessageResponse {
    pub id: String,
    pub content: String,
    pub created_at: String,
    pub user_id: i32, // 0 est réservé pour le Bot système
}

/// Structure de requête pour l'API Groq (format OpenAI compatible).
#[derive(Serialize, Debug)]
pub struct GroqRequest {
    pub model: String,
    pub messages: Vec<GroqMessage>,
    pub temperature: f32,
}

/// Message individuel dans l'historique de conversation Groq.
#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct GroqMessage {
    pub role: String,
    pub content: String,
}

/// Réponse brute de l'API Groq.
#[derive(Deserialize, Debug)]
pub struct GroqResponse {
    pub choices: Vec<GroqChoice>,
}

/// Choix de réponse retourné par l'IA.
#[derive(Deserialize, Debug)]
pub struct GroqChoice {
    pub message: GroqMessage,
}