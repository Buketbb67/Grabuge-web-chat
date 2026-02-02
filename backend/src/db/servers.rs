use sqlx::MySqlPool;

pub async fn create_server_db(
    pool: &MySqlPool,
    user_id: i32,
    name: String,
) -> Result<i32, sqlx::Error> {
    let mut tx = pool.begin().await?;

    let server_result = sqlx::query!(
        "INSERT INTO servers (name) VALUES (?)",
        name
    )
    .execute(&mut *tx)
    .await?;

    let server_id = server_result.last_insert_id() as i32;

    sqlx::query!(
        "INSERT INTO list_user_and_server (ID_server, ID_user, role) VALUES (?, ?, 'owner')",
        server_id,
        user_id,
    )
    .execute(&mut *tx)
    .await?;

    tx.commit().await?;

    Ok(server_id)
}

pub async fn get_server_details_db(
    pool: &MySqlPool,
    server_id: i32,
) -> Result<(String, i64), sqlx::Error> {
    let row = sqlx::query!(
        r#"
        SELECT 
            s.name as `name!`,
            COUNT(l.ID_user) as `member_count!`
        FROM servers s
        LEFT JOIN list_user_and_server l ON s.ID_servers = l.ID_server
        WHERE s.ID_servers = ?
        GROUP BY s.ID_servers, s.name
        "#,
        server_id
    )
    .fetch_one(pool)
    .await?;

    Ok((row.name, row.member_count))
}

pub async fn list_server_members_db(
    pool: &MySqlPool,
    server_id: i32,
) -> Result<Vec<(String, String)>, sqlx::Error> {
    let rows = sqlx::query!(
        "SELECT u.username, l.role 
         FROM users u 
         JOIN list_user_and_server l ON u.ID_users = l.ID_user 
         WHERE l.ID_server = ?",
        server_id
    )
    .fetch_all(pool)
    .await?;

    Ok(rows.into_iter().map(|row| (
        row.username, 
        row.role.unwrap_or_else(|| "member".to_string())
    )).collect())
}

pub async fn update_server_db(
    pool: &MySqlPool,
    server_id: i32,
    name: String,
) -> Result<u64, sqlx::Error> {
    let result = sqlx::query!(
        "UPDATE servers SET name = ? WHERE ID_servers = ?",
        name,
        server_id
    )
    .execute(pool)
    .await?;

    Ok(result.rows_affected())
}

pub async fn delete_server_db(
    pool: &MySqlPool,
    server_id: i32,
) -> Result<u64, sqlx::Error> {
    let result = sqlx::query!(
        "DELETE FROM servers WHERE ID_servers = ?",
        server_id
    )
    .execute(pool)
    .await?;

    Ok(result.rows_affected())
}

pub async fn join_server_db(
    pool: &MySqlPool,
    server_id: i32,
    user_id: i32,
) -> Result<u64, sqlx::Error> {
    let result = sqlx::query!(
        "INSERT INTO list_user_and_server (ID_server, ID_user) VALUES (?, ?)",
        server_id,
        user_id
    )
    .execute(pool)
    .await?;

    Ok(result.rows_affected())
}


pub async fn leave_server_db(
    pool: &MySqlPool,
    server_id: i32,
    user_id: i32,
) -> Result<u64, sqlx::Error> {
    let result = sqlx::query!(
        "DELETE FROM list_user_and_server WHERE ID_server = ? AND ID_user = ?",
        server_id,
        user_id
    )
    .execute(pool)
    .await?;

    Ok(result.rows_affected())
}

pub async fn get_user_servers_db(
    pool: &MySqlPool,
    id: i32,
) -> Result<Vec<(i32, String, String)>, sqlx::Error> {
    let rows = sqlx::query!(
        r#"
        SELECT 
            s.ID_servers as `id_serv!`, 
            s.name as `name!`, 
            l.role as `role!` 
        FROM servers s
        JOIN list_user_and_server l ON s.ID_servers = l.ID_server
        WHERE l.ID_user = ? AND l.role != 'banned'
        "#,
        id
    )
    .fetch_all(pool)
    .await?;

    Ok(rows.into_iter().map(|r| (r.id_serv, r.name, r.role)).collect())
}