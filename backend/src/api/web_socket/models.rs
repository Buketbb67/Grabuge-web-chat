use serde::{Deserialize, Serialize};

/// Payload reçu lorsqu'un client souhaite rejoindre un salon spécifique.
#[derive(Debug, Deserialize)]
pub struct JoinChannelPayload {
    /// L'identifiant unique du salon à rejoindre (ex: `1`, `42`).
    pub channel_id: i32,
}

/// Payload reçu lorsqu'un client envoie un message texte.
#[derive(Debug, Deserialize)]
pub struct MessagePayload {
    /// L'ID du salon cible.
    pub channel_id: i32,
    /// Le contenu textuel du message.
    pub content: String,
    // TODO: Ajouter le support pour les mentions ou les emojis plus tard [cite: 165]
}

/// Structure de réponse envoyée à tous les clients d'un salon lors d'un nouveau message.
#[derive(Debug, Serialize)]
pub struct MessageResponse {
    /// UUID du message (généré par la base de données).
    pub id: String,
    /// Contenu du message.
    pub content: String,
    /// Date de création au format ISO 8601.
    pub created_at: String,
    /// ID de l'utilisateur ayant envoyé le message.
    pub user_id: i32,
}