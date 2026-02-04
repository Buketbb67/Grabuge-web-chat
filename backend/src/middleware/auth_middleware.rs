use axum::{
    body::Body,
    http::{Request, StatusCode},
    middleware::Next,
    response::Response,
};

use crate::{utils::jwt};

/// fonction middleware pour authentifier les utilisateurs via JWT
/// let auth_header permet de récupérer le header Authorization
/// let token pour vérifier le token JWT dans le header Authorization
/// let claims pour voir si le token est valide, extrait le user_id et le stocke dans les extensions de la requête
/// Sinon, retourne une erreur 401 Unauthorized
/// Enfin, on appelle la route 

pub async fn auth_middleware(
    mut req: Request<Body>,
    next: Next,
) -> Result<Response, StatusCode> {
    let auth_header = req
        .headers()
        .get("Authorization")
        .and_then(|h| h.to_str().ok());

    let token = match auth_header {
        Some(header) if header.starts_with("Bearer ") => {
            header.trim_start_matches("Bearer ")
        }
        _ => return Err(StatusCode::UNAUTHORIZED),
    };

    let user_id_str = jwt::is_valid(token)
        .map_err(|_| StatusCode::UNAUTHORIZED)?;

    // --- LA CORRECTION ICI ---
    // On convertit directement la String reçue en nombre i32
    let user_id = user_id_str.parse::<i32>()
        .map_err(|_| StatusCode::UNAUTHORIZED)?;

    // On insère l'i32, pas la String
    req.extensions_mut().insert(user_id); 

    Ok(next.run(req).await)
}