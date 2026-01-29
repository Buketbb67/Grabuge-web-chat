use super::models::{GroqRequest, GroqMessage, GroqResponse};
use std::env;
use rand::Rng;

/// Point d'entrée pour traiter une commande textuelle.
///
/// Analyse le message, détermine si c'est une commande connue, et exécute la logique associée.
///
/// # Arguments
///
/// * `full_message` - Le contenu complet du message (ex: "/ask Bonjour").
///
/// # Retourne
///
/// * `Option<String>` - Le message de réponse du bot si applicable, sinon None.
pub async fn dispatch(full_message: &str) -> Option<String> {
    // Séparation de la commande et des arguments
    let mut parts = full_message.splitn(2, ' ');
    let command = parts.next()?;
    let args = parts.next().unwrap_or("");

    match command {
        "/ask" => handle_groq(args).await,
        "/dice" => Some(handle_dice()),
        "/help" => Some(handle_help()),
        _ => None, // Commande inconnue, on ignore
    }
}

/// Gère la commande /ask en interrogeant l'API Groq.
///
/// # Arguments
///
/// * `question` - Le prompt envoyé par l'utilisateur.
async fn handle_groq(question: &str) -> Option<String> {
    if question.trim().is_empty() {
        return Some("Erreur : Veuillez poser une question apres /ask.".to_string());
    }

    match call_groq_api(question).await {
        Ok(response) => Some(response),
        Err(e) => {
            println!("Erreur API Groq : {:?}", e);
            Some("Erreur : Impossible de contacter le service IA pour le moment.".to_string())
        }
    }
}

/// Gère la commande /dice pour lancer un dé à 6 faces.
fn handle_dice() -> String {
    let mut rng = rand::thread_rng();
    let result: u8 = rng.gen_range(1..=6);
    format!("Resultat du de : {}", result)
}

/// Gère la commande /help pour afficher l'aide.
fn handle_help() -> String {
    "Commandes disponibles :\n- /ask <question> : Interroger l'IA\n- /dice : Lancer un de\n- /help : Afficher l'aide".to_string()
}

/// Effectue l'appel HTTP vers l'API Groq via Reqwest.
///
/// Nécessite que la variable d'environnement GROQ_API_KEY soit définie.
async fn call_groq_api(prompt: &str) -> Result<String, Box<dyn std::error::Error>> {
    let api_key = env::var("GROQ_API_KEY").unwrap_or_default();
    let client = reqwest::Client::new();

    let payload = GroqRequest {
        model: "llama-3.3-70b-versatile".to_string(),
        messages: vec![
            GroqMessage {
                role: "system".to_string(),
                content: "Tu es un assistant utile et concis tu peux répondre à n'importe quelle question.".to_string(),
            },
            GroqMessage {
                role: "user".to_string(),
                content: prompt.to_string(),
            }
        ],
        temperature: 0.7,
    };

    let res = client.post("https://api.groq.com/openai/v1/chat/completions")
        .header("Authorization", format!("Bearer {}", api_key))
        .json(&payload)
        .send()
        .await?;

    if !res.status().is_success() {
        return Err(format!("Code statut API : {}", res.status()).into());
    }

    let response_body: GroqResponse = res.json().await?;
    
    Ok(response_body.choices.first()
        .map(|c| c.message.content.clone())
        .unwrap_or_else(|| "Aucune reponse generee.".to_string()))
}