#[cfg(test)]

mod channel_tests {
    use sqlx::mysql::MySqlPoolOptions;
    use grabuge::db::servers;
    use axum::response::IntoResponse;
    use axum::{extract::State, Json, extract::Path};
    use dotenvy;

    ///Test the creation of a channel inside a server and the function that deletes it
    #[tokio::test]
    async fn test_create_delete_server() {
        //First, initialize connection to Database
        dotenvy::dotenv().ok();
        let database_url = std::env::var("DATABASE_URL")
            .expect("DATABASE_URL must be set");
        
        let pool = MySqlPoolOptions::new()
            .max_connections(5)
            .connect(&database_url)
            .await
            .unwrap();

    }
}