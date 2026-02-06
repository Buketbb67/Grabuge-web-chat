//test in server delete server channels
#[cfg(test)]

mod channel_tests {
    use socketioxide::service;
    use sqlx::mysql::MySqlPoolOptions;
    use dotenvy;
    use grabuge::db;
    use tower_http::services;
    use grabuge;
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
        let result = db::auth::create_user_db(&pool, "Sudo_update_message_service".to_string(),
        "sudo_update_message_service@sudo_update_message_service.com".to_string(),
        "sudo_update_message_service".to_string()).await;
        let id_user = result.unwrap() as i32;

        //Now create a 2nd user
        let result = db::auth::create_user_db(&pool, "sudo_update_message_service_2".to_string(),
        "sudo_update_message_service_2@sudo_update_message_service_2.com".to_string(),
        "sudo_update_message_service_2".to_string()).await;
        let id_user_2 = result.unwrap() as i32;

        //Create server
        let serv_name = "Test_create_channel".to_string();
        let server = db::servers::create_server_db(&pool, id_user, serv_name).await;
        assert!(server.is_ok(), "Function did not terminate correctly");
        let id_server = server.unwrap() as i32;

        //User join server
        let result = db::servers::join_server_db(&pool, id_server, id_user_2).await;

        //Create channel
        let channel_name = "chan_create_channel".to_string();
        let server = db::channels::create_channel_db(&pool,channel_name,id_server).await;
        let id_channel = server.unwrap() as i32;

        //Send message
        let message = "Salut c'est Franck Leboeuf.".to_string();
        let result = db::messages::send_message_db(&pool,id_user,id_channel,message).await;
        let id_message = result.unwrap() as i32;

        //Check 
        let message_details = db::messages::get_message_details(&pool, id_message).await.unwrap();
        let message = &message_details[0].2;
        assert_eq!(message,&"Salut c'est Franck Leboeuf.".to_string());

        //Update message
        let message_updated ="Salut ce n'est pas Franck Leboeuf.".to_string();
        let result = grabuge::services::message_service::update_message(&pool,id_message,message_updated,id_user).await;

        //Check 
        let message_updated ="Salut ce n'est pas Franck Leboeuf.".to_string();
        let message_details = db::messages::get_message_details(&pool, id_message).await.unwrap();
        let message = &message_details[0].2;
        assert_eq!(message,&message_updated);

        //Update message
        let message ="Menteur!".to_string();
        let result = grabuge::services::message_service::update_message(&pool,id_message,message,id_user_2).await;

        //Check 
        let message_details = db::messages::get_message_details(&pool, id_message).await.unwrap();
        let message = &message_details[0].2;
        assert_eq!(message,&message_updated);

        //Delete user
        let result = db::user::delete_user_db(&pool, id_user).await;
        let result = db::user::delete_user_db(&pool, id_user_2).await;

        //Delete server
        let result = db::servers::delete_server_db(&pool, id_server).await;

        //Delete channel
        let result = db::channels::delete_channel_db(&pool, id_channel);

        //Delete message
        let result = db::messages::delete_message_db(&pool, id_user, id_message);


    }
}