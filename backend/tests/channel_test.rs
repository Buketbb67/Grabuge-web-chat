//test in server delete server channels
#[cfg(test)]

mod channel_tests {
    use sqlx::mysql::MySqlPoolOptions;
    use dotenvy;
    use grabuge::db;
    ///We test here all the function of the file db/channels.rs
    
    ///Test the creation of a channel inside a server and the function that deletes it
    #[tokio::test]
    async fn test_create_delete_channel() {
        //First, initialize connection to Database
        dotenvy::dotenv().ok();
        let database_url = std::env::var("DATABASE_URL")
            .expect("DATABASE_URL must be set");
        
        let pool = MySqlPoolOptions::new()
            .max_connections(5)
            .connect(&database_url)
            .await
            .unwrap();

        //Now create a user
        let result = db::auth::create_user_db(&pool, "Sudo_create_channel".to_string(),
        "sudo_create_channel@sudo_create_channel.com".to_string(),
        "sudo_create_channel".to_string()).await;
        let id_user = result.unwrap() as i32;

        //Create server
        let serv_name = "Test_create_channel".to_string();
        let server = db::servers::create_server_db(&pool, id_user, serv_name).await;
        assert!(server.is_ok(), "Function did not terminate correctly");
        let id_server = server.unwrap() as i32;

        //Create channel
        let channel_name = "chan_create_channel".to_string();
        let server = db::channels::create_channel_db(&pool,channel_name,id_server).await;
        assert!(server.is_ok(), "Function did not terminate correctly");
        let id_channel = server.unwrap() as i32;

        //Check if channel is in server
        let channels = db::channels::get_server_channels_db(&pool, id_server).await;
        let chan_details = channels.unwrap();
        let channel = (id_channel,"chan_create_channel".to_string());
        assert_eq!(chan_details[0],channel);

        //Delete user
        let result = db::user::delete_user_db(&pool, id_user).await;

        //Delete server
        let result = db::servers::delete_server_db(&pool, id_server).await;

        //Delete channel
        let result = db::channels::delete_channel_db(&pool, id_channel);

        //Check if channel is deleted
        let channels = db::channels::get_server_channels_db(&pool, id_server).await;
        let chan_details = channels.unwrap();
        let channel = (id_channel,"chan_create_channel".to_string());
        assert_eq!(chan_details.len(),0);


    }

     #[tokio::test]
    async fn test_update_channel() {
        //First, initialize connection to Database
        dotenvy::dotenv().ok();
        let database_url = std::env::var("DATABASE_URL")
            .expect("DATABASE_URL must be set");
        
        let pool = MySqlPoolOptions::new()
            .max_connections(5)
            .connect(&database_url)
            .await
            .unwrap();

        //Now create a user
        let result = db::auth::create_user_db(&pool, "Sudo_update_channel".to_string(),
        "sudo_update_channel@sudo_update_channel.com".to_string(),
        "sudo_update_channel".to_string()).await;
        let id_user = result.unwrap() as i32;

        //Create server
        let serv_name = "Test_update_channel".to_string();
        let server = db::servers::create_server_db(&pool, id_user, serv_name).await;
        assert!(server.is_ok(), "Function did not terminate correctly");
        let id_server = server.unwrap() as i32;

        //Create channel
        let channel_name = "chan_create_channel".to_string();
        let server = db::channels::create_channel_db(&pool,channel_name,id_server).await;
        assert!(server.is_ok(), "Function did not terminate correctly");
        let id_channel = server.unwrap() as i32;

        //Update channel
        let channel_name = "updated_chan".to_string();
        let result = db::channels::update_channel_db(&pool, id_channel, channel_name).await;

        //Check if channel is in server
        let channels = db::channels::get_server_channels_db(&pool, id_server).await;
        let chan_details = channels.unwrap();
        let channel = (id_channel,"updated_chan".to_string());
        assert_eq!(chan_details[0],channel);

        //Delete user
        let result = db::user::delete_user_db(&pool, id_user).await;

        //Delete server
        let result = db::servers::delete_server_db(&pool, id_server).await;

        //Delete channel
        let result = db::channels::delete_channel_db(&pool, id_channel);


    }
}