use axum::{
    http::{Request, StatusCode},
    middleware::Next,
    response::Response,
};
use crate::utils::jwt;

pub async fn auth_middleware<B>(
    mut req: Request<B>,
    next: Next<B>,
) -> Result<Response, StatusCode> {

    /// Récupérer le header Authorization
    let auth_header = req
        .headers()
        .get("Authorization")
        .and_then(|h| h.to_str().ok());

    /// Vérifier le token
    let token = match auth_header {
        Some(header) if header.starts_with("Bearer ") => {
            header.trim_start_matches("Bearer ")
        }
        _ => return Err(StatusCode::UNAUTHORIZED),
    };

    /// Valider le JWT
    let claims = jwt::is_valid(token)
        .map_err(|_| StatusCode::UNAUTHORIZED)?;

    /// Stocker le user_id dans la requête (pour les handlers)
    req.extensions_mut().insert(claims.sub);

    /// Continuer vers la route
    Ok(next.run(req).await)
}
