use sqlx::MySqlPool;
use sqlx::types::chrono::NaiveDateTime;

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
) -> Result<Vec<(i32, i32, String, String, NaiveDateTime)>, sqlx::Error> {
    let rows = sqlx::query!(
        r#"
        SELECT 
            m.id as `id_message!`, 
            m.ID_expeditor as `id_expeditor!`, 
            u.username as `username!`,
            m.message as `message!`,
            m.send_date as `send_date!`
        FROM messages m
        JOIN users u ON m.ID_expeditor = u.ID_users
        WHERE m.ID_channel = ? 
        ORDER BY m.send_date DESC 
        LIMIT 50
        "#,
        channel_id
    )
    .fetch_all(pool)
    .await?;

    Ok(rows.into_iter().map(|r| (
        r.id_message, 
        r.id_expeditor, 
        r.username,
        r.message, 
        r.send_date
    )).collect())
}

pub async fn update_message_db(pool: &MySqlPool, message_id: i32, name: String) -> Result<u64, sqlx::Error> {
    let res = sqlx::query!("UPDATE messages SET message = ? WHERE id = ?", name, message_id).execute(pool).await?;
    Ok(res.rows_affected())
}

pub async fn delete_message_by_id_db(
    pool: &MySqlPool,
    message_id: i32,
) -> Result<u64, sqlx::Error> {
    let result = sqlx::query!(
        "DELETE FROM messages WHERE id = ?",
        message_id
    )
    .execute(pool)
    .await?;

    Ok(result.rows_affected())
}

pub async fn get_channel_id_by_message(
    pool: &MySqlPool,
    message_id: i32,
) -> Result<i32, sqlx::Error> {
    let row = sqlx::query!(
        "SELECT ID_channel FROM messages WHERE id = ?",
        message_id
    )
    .fetch_one(pool)
    .await?;

    Ok(row.ID_channel)
}

pub async fn get_message_details(
    pool: &MySqlPool,
    message_id: i32,
) -> Result<Vec<(i32, i32, String, NaiveDateTime)>, sqlx::Error> {
    let rows = sqlx::query!(
        r#"
        SELECT 
            m.id as `id_message!`, 
            m.ID_expeditor as `id_expeditor!`, 
            m.message as `message!`,
            m.send_date as `send_date!`
        FROM messages m
        WHERE m.id = ? 
        "#,
        message_id
    )
    .fetch_all(pool)
    .await?;

    Ok(rows.into_iter().map(|r| (
        r.id_message, 
        r.id_expeditor, 
        r.message, 
        r.send_date
    )).collect())
}

// pub async fn delete_messages_by_user(
//     pool: &MySqlPool,
//     user_id: i32,
// ) -> Result<u64, sqlx::Error> {
//     let result = sqlx::query!(
//         "DELETE FROM messages WHERE ID_expeditor = ?",
//         user_id
//     )
//     .execute(pool)
//     .await?;
    
//     Ok(result.rows_affected())
// }