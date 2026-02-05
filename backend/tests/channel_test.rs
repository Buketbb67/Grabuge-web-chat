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

    ///test the function that update the name of a channel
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
        let result = db::channels::delete_channel_db(&pool, id_channel).await;


    }

    ///Test the channel exist function
    #[tokio::test]
    async fn test_channel_exist() {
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
        let result = db::auth::create_user_db(&pool, "Sudo_check_exist_channel".to_string(),
        "sudo_check_exist_channel@sudo_check_exist_channel.com".to_string(),
        "sudo_check_exist_channel".to_string()).await;
        let id_user = result.unwrap() as i32;

        //Create server
        let serv_name = "Test_check_exist_channel".to_string();
        let server = db::servers::create_server_db(&pool, id_user, serv_name).await;
        let id_server = server.unwrap() as i32;

        //Create channel
        let channel_name = "chan_check_exist_channel".to_string();
        let server = db::channels::create_channel_db(&pool,channel_name,id_server).await;
        let id_channel = server.unwrap() as i32;

        //Check if channel is in server
        let channels = db::channels::channel_exists(&pool, id_channel).await.unwrap();
        assert!(channels, "Channel did not exist");

        //Delete user
        let result = db::user::delete_user_db(&pool, id_user).await;

        //Delete server
        let result = db::servers::delete_server_db(&pool, id_server).await;

        //Delete channel
        let result = db::channels::delete_channel_db(&pool, id_channel).await;

    }

    ///Test the function that return the id of the server and get chanel details
    #[tokio::test]
    async fn test_get_server_id() {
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
        let result = db::auth::create_user_db(&pool, "Sudo_get_idserv".to_string(),
        "sudo_get_idserv@sudo_get_idserv.com".to_string(),
        "sudo_get_idserv".to_string()).await;
        let id_user = result.unwrap() as i32;

        //Create server
        let serv_name = "Test_get_idserv".to_string();
        let server = db::servers::create_server_db(&pool, id_user, serv_name).await;
        assert!(server.is_ok(), "Function did not terminate correctly");
        let id_server = server.unwrap() as i32;

        //Create 2nde server
        let serv_name = "Test_get_idserv_2".to_string();
        let server = db::servers::create_server_db(&pool, id_user, serv_name).await;
        assert!(server.is_ok(), "Function did not terminate correctly");
        let id_server_2 = server.unwrap() as i32;

        //Create channel
        let channel_name = "chan_get_idserv".to_string();
        let server = db::channels::create_channel_db(&pool,channel_name,id_server).await;
        assert!(server.is_ok(), "Function did not terminate correctly");
        let id_channel = server.unwrap() as i32;

        //Create channel
        let channel_name = "chan_get_idserv".to_string();
        let server = db::channels::create_channel_db(&pool,channel_name,id_server_2).await;
        assert!(server.is_ok(), "Function did not terminate correctly");
        let id_channel_2 = server.unwrap() as i32;

        //Test get channel serv id
        let result = db::channels::get_channel_server_id(&pool, id_channel).await.unwrap();
        assert_eq!(result,id_server);
        let result = db::channels::get_channel_server_id(&pool, id_channel_2).await.unwrap();
        assert_eq!(result,id_server_2);

        //Delete user
        let result = db::user::delete_user_db(&pool, id_user).await;

        //Delete server
        let result = db::servers::delete_server_db(&pool, id_server).await;

        //Delete channel
        let result = db::channels::delete_channel_db(&pool, id_channel).await;
        assert!(result.is_ok(), "Function did not terminate correctly");
        let result = db::channels::delete_channel_db(&pool, id_channel_2).await;
        assert!(result.is_ok(), "Function did not terminate correctly");

    }

     ///Test the creation of a channel inside a server and the function that deletes it
    #[tokio::test]
    async fn test_check_user_access() {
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
        let result = db::auth::create_user_db(&pool, "Sudo_check_access_chan".to_string(),
        "sudo_check_access_chan@sudo_check_access_chan.com".to_string(),
        "sudo_check_access_chan".to_string()).await;
        let id_user = result.unwrap() as i32;

        //Now create a 2nd user
        let result = db::auth::create_user_db(&pool, "Sudo_check_access_chan_2".to_string(),
        "sudo_check_access_chan_2@sudo_check_access_chan.com_2".to_string(),
        "sudo_check_access_chan_2".to_string()).await;
        let id_user_2 = result.unwrap() as i32;

        //Create server
        let serv_name = "Test_check_access_chan".to_string();
        let server = db::servers::create_server_db(&pool, id_user, serv_name).await;
        let id_server = server.unwrap() as i32;

        //Create channel
        let channel_name = "chan_check_access".to_string();
        let server = db::channels::create_channel_db(&pool,channel_name,id_server).await;
        let id_channel = server.unwrap() as i32;

        //Check if user has access
        let access = db::channels::user_can_access_channel(&pool, id_user, id_channel).await.unwrap();
        assert!(access, "The first user does not have access");
        let access = db::channels::user_can_access_channel(&pool, id_user_2, id_channel).await.unwrap();
        assert!(!access, "The second user have access");

        //Delete user
        let result = db::user::delete_user_db(&pool, id_user).await;
        let result = db::user::delete_user_db(&pool, id_user_2).await;

        //Delete server
        let result = db::servers::delete_server_db(&pool, id_server).await;

        //Delete channel
        let result = db::channels::delete_channel_db(&pool, id_channel);


    }

    ///Test the creation of a channel inside a server and the function that deletes it
    #[tokio::test]
    async fn test_delete_servers_channel() {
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
        let result = db::auth::create_user_db(&pool, "Sudo_delete_server_chans".to_string(),
        "sudo_delete_server_chans@sudo_delete_server_chans.com".to_string(),
        "sudo_delete_server_chans".to_string()).await;
        let id_user = result.unwrap() as i32;

        //Create server
        let serv_name = "Test_delete_server_chans".to_string();
        let server = db::servers::create_server_db(&pool, id_user, serv_name).await;
        assert!(server.is_ok(), "Function did not terminate correctly");
        let id_server = server.unwrap() as i32;

        //Create channel
        let channel_name = "chan_delete_server_chans".to_string();
        let server = db::channels::create_channel_db(&pool,channel_name,id_server).await;
        assert!(server.is_ok(), "Function did not terminate correctly");
        let id_channel = server.unwrap() as i32;

        //Create channel
        let channel_name = "chan_delete_server_chans_2".to_string();
        let server = db::channels::create_channel_db(&pool,channel_name,id_server).await;
        assert!(server.is_ok(), "Function did not terminate correctly");
        let id_channel_2 = server.unwrap() as i32;

        //Delete channel
        let result = db::servers::delete_server_channels(&pool, id_server).await;
        assert!(result.is_ok(), "Function did not terminate correctly");

        //Check if deleted
        let channels = db::channels::get_server_channels_db(&pool, id_server).await;
        let chan_details = channels.unwrap();
        assert_eq!(chan_details.len(),0);

        //Delete user
        let result = db::user::delete_user_db(&pool, id_user).await;

        //Delete server
        let result = db::servers::delete_server_db(&pool, id_server).await;

        //Delete channel
        let result = db::channels::delete_channel_db(&pool, id_channel).await;

    }

    ///Test the function that return the nb of message in channel
    #[tokio::test]
    async fn test_get_channel_details() {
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
        let result = db::auth::create_user_db(&pool, "Sudo_details_channel".to_string(),
        "sudo_details_channel@sudo_details_channel.com".to_string(),
        "sudo_details_channel".to_string()).await;
        let id_user = result.unwrap() as i32;

        //Create server
        let serv_name = "Test_details_channel".to_string();
        let server = db::servers::create_server_db(&pool, id_user, serv_name).await;
        assert!(server.is_ok(), "Function did not terminate correctly");
        let id_server = server.unwrap() as i32;

        //Create channel
        let channel_name = "chan_details_channel".to_string();
        let server = db::channels::create_channel_db(&pool,channel_name,id_server).await;
        assert!(server.is_ok(), "Function did not terminate correctly");
        let id_channel = server.unwrap() as i32;

        //Check nb of message in this channel
        let result = db::channels::get_channel_details_db(&pool, id_channel).await;
        assert!(result.is_ok(), "Function did not terminate correctly");
        let details = result.unwrap();
        assert_eq!(details.0,"chan_details_channel".to_string());
        assert_eq!(details.1,0);

        //Send a message
        let message = "Salut c'est Franck Leboeuf.".to_string();
        let result = db::messages::send_message_db(&pool,id_user,id_channel,message).await;
        let id_message = result.unwrap() as i32;

        //Check nb of message in this channel
        let result = db::channels::get_channel_details_db(&pool, id_channel).await;
        assert!(result.is_ok(), "Function did not terminate correctly");
        let details = result.unwrap();
        assert_eq!(details.0,"chan_details_channel".to_string());
        assert_eq!(details.1,1);

        //Delete channel
        let result = db::servers::delete_server_channels(&pool, id_server).await;
        assert!(result.is_ok(), "Function did not terminate correctly");

        //Check if deleted
        let channels = db::channels::get_server_channels_db(&pool, id_server).await;
        let chan_details = channels.unwrap();
        assert_eq!(chan_details.len(),0);

        //Delete user
        let result = db::user::delete_user_db(&pool, id_user).await;

        //Delete server
        let result = db::servers::delete_server_db(&pool, id_server).await;

        //Delete channel
        let result = db::channels::delete_channel_db(&pool, id_channel).await;

    }
}