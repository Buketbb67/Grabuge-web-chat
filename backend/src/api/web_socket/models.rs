use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct JoinChannelPayload {
    pub channel_id: i32,
    pub token: String,
}

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct MessagePayload {
    pub content: String,
    pub channel_id: i32,
}

#[derive(Debug, Serialize, Clone)]
pub struct MessageResponse {
    pub id: String,
    pub content: String,
    pub created_at: String,
    pub user_id: i32,
    pub username: String,
}

#[derive(Serialize, Debug)]
pub struct GroqRequest {
    pub model: String,
    pub messages: Vec<GroqMessage>,
    pub temperature: f32,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct GroqMessage {
    pub role: String,
    pub content: String,
}

#[derive(Deserialize, Debug)]
pub struct GroqResponse {
    pub choices: Vec<GroqChoice>,
}

#[derive(Deserialize, Debug)]
pub struct GroqChoice {
    pub message: GroqMessage,
}