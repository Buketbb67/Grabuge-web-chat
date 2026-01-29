/// ce fichier comporte les fonctions qui permettent d'envoyer les données à la base de données

use bcrypt::verify;
use sqlx::MySqlPool;
use bcrypt::{hash, DEFAULT_COST};

/// créer nv user dans la db  
/// le result = u64 signifie que c'est un nbr entier sup à 0 pour incrémenter le nbr de users dans la db
pub async fn create_user_db(
    pool: &MySqlPool,
    email: &str,
    password: &str,
) -> Result<u64, String> {
    
    let hashed = hash(password, DEFAULT_COST)
        .map_err(|_| "Password hashing failed")?;

    let result = sqlx::query!(
    "INSERT INTO users (username, email, password_hash) VALUES (?, ?, ?)",
    username,
    email,
    hashed,
    )

    .execute(pool)
    .await
    .map_err(|_| "Database error")?;

    Ok(result.last_insert_id())
}

/// quand un utilisateur se connecte, on envoie à la db 
pub async fn login_user_db(
    pool: &MySqlPool,
    email: &str,
    password: &str,
) -> Result<DbUser, String> {

    let user = sqlx::query!(
        "SELECT ID_users, username, password_hash FROM users WHERE email = ?",
        email
    )
    .fetch_optional(pool)
    .await
    .map_err(|_| "Database error")?;

    let user = match user {
        Some(u) => u,
        None => return Err("Invalid credentials".into()),
    };

    let is_valid = verify(password, &user.password_hash)
        .map_err(|_| "Password verification failed")?;

    if !is_valid {
        return Err("Invalid credentials".into());
    }

    Ok(DbUser {
        id: user.ID_users,
        username: user.username,
        password_hash: user.password_hash,
    })
}

/// changement de role d'un user ex passer de admin a member
pub async fn change_role_user_db(
    pool: &MySqlPool,
    user_role: &str,
    user_id: i32,
    server_id: i32,
)   -> Result<(), String> {

    let result = sqlx::query!(
        "UPDATE list_user_and_server SET role = ? WHERE ID_user = ? AND ID_server = ?",
        user_role,
        user_id,
        server_id,
    ) 
    .execute(pool)
    .await
    .map_err(|_| "Database error")?;
    if result.rows_affected() == 0 {
        return Err("User not found or not authorized".into());
    }

    Ok(())
}

/// changer status du user quand il est co dans la db la modif offline/online se lance sur auth.rs
/// cette fonction vaut aussi pour la déconnection d'un user
pub async fn change_user_status_db(
    pool: &MySqlPool,
    statut: &str,
    user_id: i32, 
) -> Result<Status, String> {

    let result = sqlx::query!(
        "UPDATE users SET statut = ? WHERE ID_users=?",
        statut,
        user_id,  
    )
    .execute(pool)
    .await
    .map_err(|_| "Database error")?;

   Ok(())

}

/// quand qq1 écrit un nv message dans un channel
pub async fn new_message_db(
    pool: &MySqlPool,
    message: &str,
    channel_id: i32,
    user_id: i32,
) -> Result<u64, String> {
    
    let result = sqlx::query!(
        "INSERT INTO messages (ID_channel, ID_expeditor, message) VALUES (?, ?, ?)",
        channel_id,
        user_id,
        message,
    )
    .execute(pool)
    .await
    .map_err(|_| "Database error")?;

    Ok(result.last_insert_id())
}

/// supprimer un message de la db
pub async fn delete_message_db(
    pool: &MySqlPool,
    message_id : i32,
    user_id: i32,
) -> Result<(), String> {
    
    let result = sqlx::query!(
        "DELETE FROM messages WHERE id=? AND ID_expeditor = ?",
        message_id,
        user_id,
    )
    .execute(pool)
    .await
    .map_err(|_| "Database error")?;

    if result.rows_affected() == 0 {
        return Err("Message not found or not authorized".into());
    }

    Ok(())
}

/// création d'un nv serveur
pub async fn new_server_db(
    pool: &MySqlPool,
    name : &str,
) -> Result<u64, String> {

    let result = sqlx::query!(
        "INSERT INTO servers (name) VALUES (?)", 
        name,
    )
    .execute(pool)
    .await
    .map_err(|_| "Database error")?;

    Ok(result.last_insert_id())
}

/// suppression d'un serveur
pub async fn delete_server_db(
    pool: &MySqlPool,
    server_id : i32,
) -> Result<(), String> {

    let result = sqlx::query!(
        "DELETE FROM servers WHERE ID_servers=?",
        server_id,
    )
    .execute(pool)
    .await
    .map_err(|_| "Database error")?;

    if result.rows_affected() == 0 {
        return Err("Server not found or not authorized".into());
    }

    Ok(())
}

/// nv participant à un serveur 
pub async fn new_member_server_db(
    pool: &MySqlPool,
    server_id : i32,
    user_id : i32,
) -> Result<(), String> {

    let result = sqlx::query!(
        "INSERT INTO list_user_and_server (ID_server, ID_user) VALUES (?, ?)",
        server_id,
        user_id,
    )
    .execute(pool)
    .await
    .map_err(|e| format!("Database error: {}", e))?;

    Ok(())
}

/// un particiant quitte un serveur 
pub async fn exit_member_server_db(
    pool: &MySqlPool,
    server_id : i32,
    user_id : i32,
) -> Result<(), String> {

    let result = sqlx::query!(
        "DELETE FROM list_user_and_server WHERE ID_server= ? AND ID_user = ?",
        server_id,
        user_id,
    )
    .execute(pool)
    .await
    .map_err(|e| format!("Database error: {}", e))?;

    if result.rows_affected() == 0 {
        return Err("Member not found or not authorized".into());
    }

    Ok(())
}

/// creation d'un nv channel 
pub async fn new_channel_db(
    pool: &MySqlPool,
    name : &str,
    server_id: i32,
) -> Result<u64, String> {

    let result = sqlx::query!(
        "INSERT INTO channels (name, ID_server) VALUES (?, ?)", 
        name,
        server_id,
    )
    .execute(pool)
    .await
    .map_err(|e| format!("Database error: {}", e))?;

    Ok(result.last_insert_id())
}

/// suppression d'un channel
pub async fn delete_channel_db(
    pool: &MySqlPool,
    channel_id : i32,
) -> Result<(), String> {

    let result = sqlx::query!(
        "DELETE FROM channels WHERE id=?",
        channel_id,
    )
    .execute(pool)
    .await
    .map_err(|_| "Database error")?;

    if result.rows_affected() == 0 {
        return Err("Channel not found or not authorized".into());
    }

    Ok(())
}