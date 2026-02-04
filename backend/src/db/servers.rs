use sqlx::MySqlPool;

pub async fn create_server_db(pool: &MySqlPool, user_id: i32, name: String) -> Result<i32, sqlx::Error> {
    let mut tx = pool.begin().await?;
    let server_result = sqlx::query!("INSERT INTO servers (name) VALUES (?)", name).execute(&mut *tx).await?;
    let server_id = server_result.last_insert_id() as i32;

    sqlx::query!(
        "INSERT INTO list_user_and_server (ID_server, ID_user, role) VALUES (?, ?, 'owner')",
        server_id, user_id
    ).execute(&mut *tx).await?;

    tx.commit().await?;
    Ok(server_id)
}

pub async fn get_server_details_db(pool: &MySqlPool, server_id: i32) -> Result<(String, i64), sqlx::Error> {
    let row = sqlx::query!(
        "SELECT s.name as `name!`, COUNT(l.ID_user) as `member_count!` FROM servers s 
         LEFT JOIN list_user_and_server l ON s.ID_servers = l.ID_server 
         WHERE s.ID_servers = ? GROUP BY s.ID_servers", server_id
    ).fetch_one(pool).await?;
    Ok((row.name, row.member_count))
}

pub async fn list_server_members_db(pool: &MySqlPool, server_id: i32) -> Result<Vec<(String, String)>, sqlx::Error> {
    let rows = sqlx::query!(
        "SELECT u.username, l.role FROM users u JOIN list_user_and_server l ON u.ID_users = l.ID_user WHERE l.ID_server = ?",
        server_id
    ).fetch_all(pool).await?;
    Ok(rows.into_iter().map(|r| (r.username, r.role.unwrap_or_else(|| "member".to_string()))).collect())
}

pub async fn server_exists(pool: &MySqlPool, server_id: i32) -> Result<bool, sqlx::Error> {
    let res = sqlx::query!("SELECT COUNT(*) as count FROM servers WHERE ID_servers = ?", server_id).fetch_one(pool).await?;
    Ok(res.count > 0)
}

pub async fn user_is_in_server(pool: &MySqlPool, user_id: i32, server_id: i32) -> Result<bool, sqlx::Error> {
    let res = sqlx::query!("SELECT COUNT(*) as count FROM list_user_and_server WHERE ID_user = ? AND ID_server = ?", user_id, server_id).fetch_one(pool).await?;
    Ok(res.count > 0)
}

pub async fn user_is_owner(pool: &MySqlPool, user_id: i32, server_id: i32) -> Result<bool, sqlx::Error> {
    let res = sqlx::query!("SELECT COUNT(*) as count FROM list_user_and_server WHERE ID_user = ? AND ID_server = ? AND role = 'owner'", user_id, server_id).fetch_one(pool).await?;
    Ok(res.count > 0)
}

pub async fn has_another_owner(pool: &MySqlPool, user_id: i32, server_id: i32) -> Result<bool, sqlx::Error> {
    let res = sqlx::query!("SELECT COUNT(*) as count FROM list_user_and_server WHERE ID_server = ? AND role = 'owner' AND ID_user != ?", server_id, user_id).fetch_one(pool).await?;
    Ok(res.count > 0)
}

pub async fn get_user_role(pool: &MySqlPool, user_id: i32, server_id: i32) -> Result<String, sqlx::Error> {
    let res = sqlx::query!("SELECT role FROM list_user_and_server WHERE ID_user = ? AND ID_server = ?", user_id, server_id).fetch_one(pool).await?;
    Ok(res.role.unwrap_or_else(|| "member".to_string()))
}

pub async fn get_servers_by_user(pool: &MySqlPool, user_id: i32) -> Result<Vec<(i32, String)>, sqlx::Error> {
    let rows = sqlx::query!("SELECT s.ID_servers as id, s.name FROM servers s JOIN list_user_and_server l ON s.ID_servers = l.ID_server WHERE l.ID_user = ?", user_id).fetch_all(pool).await?;
    Ok(rows.into_iter().map(|r| (r.id, r.name)).collect())
}



pub async fn join_server_db(pool: &MySqlPool, server_id: i32, user_id: i32) -> Result<u64, sqlx::Error> {
    let res = sqlx::query!("INSERT INTO list_user_and_server (ID_server, ID_user, role) VALUES (?, ?, 'member')", server_id, user_id).execute(pool).await?;
    Ok(res.rows_affected())
}

pub async fn leave_server_db(pool: &MySqlPool, server_id: i32, user_id: i32) -> Result<u64, sqlx::Error> {
    let res = sqlx::query!("DELETE FROM list_user_and_server WHERE ID_server = ? AND ID_user = ?", server_id, user_id).execute(pool).await?;
    Ok(res.rows_affected())
}

pub async fn update_server_db(pool: &MySqlPool, server_id: i32, name: String) -> Result<u64, sqlx::Error> {
    let res = sqlx::query!("UPDATE servers SET name = ? WHERE ID_servers = ?", name, server_id).execute(pool).await?;
    Ok(res.rows_affected())
}

pub async fn delete_server_db(pool: &MySqlPool, server_id: i32) -> Result<u64, sqlx::Error> {
    let res = sqlx::query!("DELETE FROM servers WHERE ID_servers = ?", server_id).execute(pool).await?;
    Ok(res.rows_affected())
}

pub async fn delete_server_messages(pool: &MySqlPool, server_id: i32) -> Result<(), sqlx::Error> {
    sqlx::query!("DELETE m FROM messages m JOIN channels c ON m.ID_channel = c.id WHERE c.ID_server = ?", server_id).execute(pool).await?;
    Ok(())
}

pub async fn delete_server_channels(pool: &MySqlPool, server_id: i32) -> Result<(), sqlx::Error> {
    sqlx::query!("DELETE FROM channels WHERE ID_server = ?", server_id).execute(pool).await?;
    Ok(())
}

pub async fn delete_server_members(pool: &MySqlPool, server_id: i32) -> Result<(), sqlx::Error> {
    sqlx::query!("DELETE FROM list_user_and_server WHERE ID_server = ?", server_id).execute(pool).await?;
    Ok(())
}

// pub async fn delete_user_from_all_servers(pool: &MySqlPool, user_id: i32) -> Result<(), sqlx::Error> {
//     sqlx::query!("DELETE FROM list_user_and_server WHERE ID_user = ?", user_id).execute(pool).await?;
//     Ok(())
// }

// pub async fn get_servers_owned_by_user(pool: &MySqlPool, user_id: i32) -> Result<Vec<i32>, sqlx::Error> {
//     let rows = sqlx::query!("SELECT ID_server FROM list_user_and_server WHERE ID_user = ? AND role = 'owner'", user_id).fetch_all(pool).await?;
//     Ok(rows.into_iter().map(|r| r.ID_server).collect())
// }