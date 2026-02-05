use sqlx::MySqlPool;

// pub struct DbUser {
//     pub username: String,
//     pub statut: Option<String>,
// }

pub struct DbUserSession {
    pub username: String,
    pub email: String,
    pub statut: Option<String>,
}

// pub async fn get_user_by_id(pool: &MySqlPool, user_id: i32) -> Result<DbUser, sqlx::Error> {
//     sqlx::query_as!(
//         DbUser,
//         "SELECT username, statut FROM users WHERE ID_users = ?",
//         user_id
//     )
//     .fetch_one(pool)
//     .await
// }

pub async fn get_user_session_db(pool: &MySqlPool, user_id: i32) -> Result<DbUserSession, sqlx::Error> {
    sqlx::query_as!(
        DbUserSession,
        "SELECT username, email, statut FROM users WHERE ID_users = ?",
        user_id
    )
    .fetch_one(pool)
    .await
}

pub async fn user_exists(pool: &MySqlPool, user_id: i32) -> Result<bool, sqlx::Error> {
    let result = sqlx::query!(
        "SELECT COUNT(*) as count FROM users WHERE ID_users = ?",
        user_id
    )
    .fetch_one(pool)
    .await?;
    Ok(result.count > 0)
}

// pub async fn update_user_status(pool: &MySqlPool, user_id: i32, status: &str) -> Result<u64, sqlx::Error> {
//     let result = sqlx::query!(
//         "UPDATE users SET statut = ? WHERE ID_users = ?",
//         status,
//         user_id
//     )
//     .execute(pool)
//     .await?;
//     Ok(result.rows_affected())
// }

pub async fn update_member_role_in_db(
    pool: &MySqlPool,
    server_id: i32,
    user_id: i32,
    role: &str,
) -> Result<u64, sqlx::Error> {
    let result = sqlx::query!(
        "UPDATE list_user_and_server SET role = ? WHERE ID_server = ? AND ID_user = ?",
        role,
        server_id,
        user_id
    )
    .execute(pool)
    .await?;
    Ok(result.rows_affected())
}

pub async fn delete_user_db(pool: &MySqlPool, user_id: i32) -> Result<u64, sqlx::Error> {
    let res = sqlx::query!("DELETE FROM users WHERE ID_users = ?", user_id).execute(pool).await?;
    Ok(res.rows_affected())
}