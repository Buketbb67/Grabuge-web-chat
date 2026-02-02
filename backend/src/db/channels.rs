use sqlx::MySqlPool;

pub async fn create_channel_db(
    pool: &MySqlPool,
    name: String,
    server_id: i32,
) -> Result<u64, sqlx::Error> {
    let result = sqlx::query!(
        "INSERT INTO channels (name, ID_server) VALUES (?, ?)",
        name,
        server_id
    )
    .execute(pool)
    .await?;

    Ok(result.last_insert_id())
}

pub async fn delete_channel_db(
    pool: &MySqlPool,
    channel_id: i32,
) -> Result<u64, sqlx::Error> {
    let result = sqlx::query!(
        "DELETE FROM channels WHERE id = ?",
        channel_id
    )
    .execute(pool)
    .await?;

    Ok(result.rows_affected())
}

pub async fn get_server_channels_db(
    pool: &MySqlPool,
    server_id: i32,
) -> Result<Vec<(i32, String)>, sqlx::Error> {
    let rows = sqlx::query!(
        "SELECT id as `id_channel!`, name as `name!`
         FROM channels 
         WHERE ID_server = ? 
         ORDER BY id",
        server_id
    )
    .fetch_all(pool)
    .await?;

    Ok(rows.into_iter().map(|r| (r.id_channel, r.name)).collect())
}

pub async fn get_channel_details_db(
    pool: &MySqlPool,
    id: i32,
) -> Result<(String, i64), sqlx::Error> {
    let row = sqlx::query!(
        r#"
        SELECT 
            name as `name!`, 
            (SELECT COUNT(*) FROM messages WHERE ID_channel = ?) as `count!`
        FROM channels 
        WHERE id = ?
        "#,
        id,
        id
    )
    .fetch_one(pool)
    .await?;

    Ok((row.name, row.count))
}

pub async fn update_channel_db(
    pool: &MySqlPool,
    id: i32,
    name: String,
) -> Result<u64, sqlx::Error>  {
    let result = sqlx::query!(
        "UPDATE channels SET name = ? WHERE id = ?",
        name,
        id
    )
    .execute(pool)
    .await?;

    Ok(result.rows_affected())
}