
use sqlx::MySqlPool;
use sqlx::mysql::MySqlQueryResult;

pub async fn create_user_db(
    pool: &MySqlPool,
    username: String,
    email: String,
    password_hash: String,
) -> Result<u64, sqlx::Error> {
    let result: MySqlQueryResult = sqlx::query!(
        "INSERT INTO users (username, email, password_hash) VALUES (?, ?, ?)",
        username,
        email,
        password_hash
    )
    .execute(pool)
    .await?;

    Ok(result.last_insert_id())
}

pub async fn login_user_db(
    pool: &MySqlPool,
    email: String,
) -> Result<Option<(i32, String)>, sqlx::Error> {
    let row = sqlx::query!(
        "SELECT ID_users as `id!`, password_hash as `hash!` FROM users WHERE email = ?",
        email
    )
    .fetch_optional(pool)
    .await?;

    Ok(row.map(|r| (r.id, r.hash)))
}