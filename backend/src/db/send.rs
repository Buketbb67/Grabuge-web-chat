use sqlx::MySqlPool;

pub async fn change_role_user_db(
    pool: &MySqlPool,
    user_role: &str,
    user_id: i32,
    server_id: i32,
) -> Result<(), String> {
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

pub async fn change_user_status_db(
    pool: &MySqlPool,
    statut: &str,
    user_id: i32, 
) -> Result<(), String> {
    sqlx::query!(
        "UPDATE users SET statut = ? WHERE ID_users = ?",
        statut,
        user_id,  
    )
    .execute(pool)
    .await
    .map_err(|_| "Database error")?;

   Ok(())
}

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

pub async fn delete_message_db(
    pool: &MySqlPool,
    message_id: i32,
    user_id: i32,
) -> Result<(), String> {
    let result = sqlx::query!(
        "DELETE FROM messages WHERE id = ? AND ID_expeditor = ?",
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

pub async fn new_server_db(
    pool: &MySqlPool,
    name: &str,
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

pub async fn delete_server_db(
    pool: &MySqlPool,
    server_id: i32,
) -> Result<(), String> {
    let result = sqlx::query!(
        "DELETE FROM servers WHERE ID_servers = ?",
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

pub async fn new_member_server_db(
    pool: &MySqlPool,
    server_id: i32,
    user_id: i32,
) -> Result<(), String> {
    sqlx::query!(
        "INSERT INTO list_user_and_server (ID_server, ID_user) VALUES (?, ?)",
        server_id,
        user_id,
    )
    .execute(pool)
    .await
    .map_err(|e| format!("Database error: {}", e))?;

    Ok(())
}

pub async fn exit_member_server_db(
    pool: &MySqlPool,
    server_id: i32,
    user_id: i32,
) -> Result<(), String> {
    let result = sqlx::query!(
        "DELETE FROM list_user_and_server WHERE ID_server = ? AND ID_user = ?",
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

pub async fn new_channel_db(
    pool: &MySqlPool,
    name: &str,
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

pub async fn delete_channel_db(
    pool: &MySqlPool,
    channel_id: i32,
) -> Result<(), String> {
    let result = sqlx::query!(
        "DELETE FROM channels WHERE id = ?",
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