use sqlx::MySqlPool;

pub async fn send_message_db(
    pool: &MySqlPool,
    user_id: i32,
    channel_id: i32,
    message: String,
) -> Result<u64, sqlx::Error> {
    let result = sqlx::query!(
        "INSERT INTO messages (ID_channel, ID_expeditor, message) VALUES (?, ?, ?)",
        channel_id,
        user_id,
        message,
    )
    .execute(pool)
    .await?;

    Ok(result.last_insert_id())
}

pub async fn delete_message_db(
    pool: &MySqlPool,
    user_id: i32,
    message_id: i32,
) -> Result<u64, sqlx::Error>{
    let result = sqlx::query!(
        "DELETE FROM messages WHERE id = ? AND ID_expeditor = ?",
        message_id,
        user_id
    )
    .execute(pool)
    .await?;

    Ok(result.rows_affected())
}

pub async fn get_channel_messages_db(
    pool: &MySqlPool,
    channel_id: i32,
) -> Result<Vec<(i32, i32, String, sqlx::types::chrono::NaiveDateTime)>, sqlx::Error> {
    let result = sqlx::query!(
        r#"
        SELECT 
            id as `id_message!`, 
            ID_expeditor as `id_expeditor!`, 
            message as `message!`,
            send_date as `send_date!`
        FROM messages 
        WHERE ID_channel = ? 
        ORDER BY send_date DESC 
        LIMIT 50
        "#,
        channel_id
    )
    .fetch_all(pool)
    .await?
    .into_iter()
    .map(|r| (
        r.id_message, 
        r.id_expeditor, 
        r.message, 
        r.send_date
    ))
    .collect();

    Ok(result)
}