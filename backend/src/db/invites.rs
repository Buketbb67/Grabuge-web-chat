use sqlx::MySqlPool;

pub async fn create_invite_code_db(
    pool: &MySqlPool,
    server_id: i32,
    code: String
) -> Result<String, sqlx::Error> {
    sqlx::query!(
        "INSERT INTO invites (server_id, code, expires_at) VALUES (?, ?, DATE_ADD(NOW(), INTERVAL 10 MINUTE))",
        server_id,
        code,
    )
    .execute(pool)
    .await?;

    Ok(code)
}

pub async fn get_server_id_from_invite(pool: &MySqlPool, code: &str) -> Result<Option<i32>, sqlx::Error> {
    let row = sqlx::query!(
        "SELECT server_id FROM invites WHERE code = ? AND expires_at > NOW()",
        code
    )
    .fetch_optional(pool)
    .await?;

    Ok(row.map(|r| r.server_id))
}