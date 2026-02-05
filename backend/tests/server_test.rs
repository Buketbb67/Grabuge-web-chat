#[cfg(test)]

mod channel_tests {
    use sqlx::mysql::MySqlPoolOptions;
    use dotenvy;
    use grabuge::db;
    ///We test here all the function of the file db/server.rs
    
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

        //Now create a user
        let result = db::auth::create_user_db(&pool, "Sudo_create_server".to_string(),
        "sudo_create_server@sudo_create_server.com".to_string(),
        "sudo_create_server".to_string()).await;
        let id_user = result.unwrap() as i32;

        //Create server
        let serv_name = "Test_create_server".to_string();
        let server = db::servers::create_server_db(&pool, id_user, serv_name).await;
        assert!(server.is_ok(), "Function did not terminate correctly");
        let id_server = server.unwrap() as i32;

        //Delete user
        let result = db::user::delete_user_db(&pool, id_user).await;

        //Delete server
        let result = db::servers::delete_server_db(&pool, id_server).await;


    }

    ///Test the function get_server_details
    #[tokio::test]
    async fn test_get_server_details() {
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
        let result = db::auth::create_user_db(&pool, "Sudo_get_server_details".to_string(),
        "sudo_get_server_details@sudo_get_server_details.com".to_string(),
        "sudo_get_server_details".to_string()).await;
        let id_user = result.unwrap() as i32;

        //Create server
        let serv_name = "Test_get_server_details".to_string();
        let server = db::servers::create_server_db(&pool, id_user, serv_name).await;
        let id_server = server.unwrap() as i32;

        //Test get server details
        let result = db::servers::get_server_details_db(&pool, id_server).await;
        let details = result.unwrap();
        let (name, member_count) = details;
        assert_eq!(name,"Test_get_server_details".to_string());
        assert_eq!(member_count,1);

        //Create a second user
        let result = db::auth::create_user_db(&pool, "Sudo_get_server_details_2".to_string(),
        "sudo_get_server_details_2@sudo_get_server_details_2.com".to_string(),
        "sudo_get_server_details_2".to_string()).await;
        let id_user_2 = result.unwrap() as i32;

        //User 2 join server
        let result = db::servers::join_server_db(&pool, id_server,id_user_2).await;

        //Test get server details
        let result = db::servers::get_server_details_db(&pool, id_server).await;
        let details = result.unwrap();
        let (name, member_count) = details;
        assert_eq!(member_count,2);


        //Delete user
        let result = db::user::delete_user_db(&pool, id_user).await;
        let result = db::user::delete_user_db(&pool, id_user_2).await;

        //Delete server
        let result = db::servers::delete_server_db(&pool, id_server).await;


    }

    ///Test the function list_serv_members_db, join and leave server
    #[tokio::test]
    async fn test_list_server_members_db_join_leave_serv() {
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
        let result = db::auth::create_user_db(&pool, "Sudo_list_member".to_string(),
        "sudo_list_member@sudo_list_member.com".to_string(),
        "sudo_list_member".to_string()).await;
        let id_user = result.unwrap() as i32;

        //Create server
        let serv_name = "Test_list_member".to_string();
        let server = db::servers::create_server_db(&pool, id_user, serv_name).await;
        let id_server = server.unwrap() as i32;

        //Create a second user
        let result = db::auth::create_user_db(&pool, "Sudo_list_member_2".to_string(),
        "sudo_list_member_2@sudo_list_member_2.com".to_string(),
        "sudo_list_member_2".to_string()).await;
        let id_user_2 = result.unwrap() as i32;

        //User 2 join server
        let result = db::servers::join_server_db(&pool, id_server,id_user_2).await;

        //Check the result of the funtion
        let server = db::servers::list_server_members_db(&pool, id_server).await;
        assert!(server.is_ok(), "Function did not terminate correctly");
        let result = server.unwrap();
        let first_user = ("Sudo_list_member".to_string(), "owner".to_string());
        let second_user = ("Sudo_list_member_2".to_string(), "member".to_string());
        assert_eq!(result[0],first_user);
        assert_eq!(result[1],second_user);

        //User 2 leave server
        let result = db::servers::leave_server_db(&pool, id_server,id_user_2).await;

        //Check the result of the funtion
        let server = db::servers::list_server_members_db(&pool, id_server).await;
        assert!(server.is_ok(), "Function did not terminate correctly");
        let result = server.unwrap();
        assert_eq!(result.len(),1);
        assert_eq!(result[0],first_user);


        //Delete user
        let result = db::user::delete_user_db(&pool, id_user).await;
        let result = db::user::delete_user_db(&pool, id_user_2).await;

        //Delete server
        let result = db::servers::delete_server_db(&pool, id_server).await;


    }

    ///Test the function server_exist
    #[tokio::test]
    async fn test_server_exist (){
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
        let result = db::auth::create_user_db(&pool, "Sudo_server_exist".to_string(),
        "sudo_server_exist@sudo_server_exist.com".to_string(),
        "sudo_server_exist".to_string()).await;
        let id_user = result.unwrap() as i32;

        //Create server
        let serv_name = "Test_server_exist".to_string();
        let server = db::servers::create_server_db(&pool, id_user, serv_name).await;
        let id_server = server.unwrap() as i32;

        //Test function server exist 
        let server = db::servers::server_exists(&pool, id_server).await;
        assert!(server.unwrap(), "Server does not exist");

        //Delete user
        let result = db::user::delete_user_db(&pool, id_user).await;

        //Delete server
        let result = db::servers::delete_server_db(&pool, id_server).await;

    }

    ///Test if the user is in server and the function is owner and if there is 2 owner
    #[tokio::test]
    async fn test_user_is_in_server_and_ownership() {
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
        let result = db::auth::create_user_db(&pool, "Sudo_in_server".to_string(),
        "sudo_in_server@sudo_in_server.com".to_string(),
        "sudo_in_server".to_string()).await;
        let id_user = result.unwrap() as i32;

        //Create server
        let serv_name = "Test_create_server".to_string();
        let server = db::servers::create_server_db(&pool, id_user, serv_name).await;
        let id_server = server.unwrap() as i32;

        //Create a second user
        let result = db::auth::create_user_db(&pool, "Sudo_in_server_2".to_string(),
        "sudo_in_server_2@sudo_in_server_2.com".to_string(),
        "sudo_in_server_2".to_string()).await;
        let id_user_2 = result.unwrap() as i32;

        //Test if they are in server
        let user_1 = db::servers::user_is_in_server(&pool,id_user,id_server).await;
        let user_2 = db::servers::user_is_in_server(&pool,id_user_2,id_server).await;
        assert!(user_1.unwrap(), "User is not in server");
        assert!(!user_2.unwrap(), "User is in server");

        //Test if he is an owner
        let user_1 = db::servers::user_is_owner(&pool,id_user,id_server).await;
        let user_2_join = db::servers::join_server_db(&pool,id_server,id_user_2).await;

        let user_2 = db::servers::user_is_owner(&pool,id_user_2,id_server).await;
        assert!(user_1.unwrap(), "User is not owner");
        assert!(!user_2.unwrap(), "User is owner");

        //Test if there is two owner
        let user_1 = db::servers::has_another_owner(&pool,id_user,id_server).await;
        assert!(!user_1.unwrap(), "There is two owners in this serv");

        let user_2 = db::user::update_member_role_in_db(&pool,id_server,id_user_2,"owner").await;
        let nb_owner = db::servers::has_another_owner(&pool,id_user,id_server).await;
        assert!(nb_owner.unwrap(), "There is only one owner in this serv");


        //Delete user
        let result = db::user::delete_user_db(&pool, id_user).await;
        let result = db::user::delete_user_db(&pool, id_user_2).await;

        //Delete server
        let result = db::servers::delete_server_db(&pool, id_server).await;


    }
    
    ///Test the function get server by user
    #[tokio::test]
    async fn test_get_server_by_user() {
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
        let result = db::auth::create_user_db(&pool, "Sudo_get_serv_by_user".to_string(),
        "sudo_get_serv_by_user@sudo_get_serv_by_user.com".to_string(),
        "sudo_get_serv_by_user".to_string()).await;
        let id_user = result.unwrap() as i32;

        //Create a second user
        let result = db::auth::create_user_db(&pool, "Sudo_get_serv_by_user_2".to_string(),
        "sudo_get_serv_by_user_2@sudo_get_serv_by_user_2.com".to_string(),
        "sudo_get_serv_by_user_2".to_string()).await;
        let id_user_2 = result.unwrap() as i32;

        //Create server
        let serv_name = "Test_get_serv_by_user".to_string();
        let server = db::servers::create_server_db(&pool, id_user, serv_name).await;
        let id_server = server.unwrap() as i32;

        //Create 2nd server
        let serv_name = "Test_get_serv_by_user_2".to_string();
        let server = db::servers::create_server_db(&pool, id_user_2, serv_name).await;
        let id_server_2 = server.unwrap() as i32;

        //Create 3rd server
        let serv_name = "Test_get_serv_by_user_3".to_string();
        let server = db::servers::create_server_db(&pool, id_user_2, serv_name).await;
        let id_server_3 = server.unwrap() as i32;

        //User join 2nd server
        let user_join_server_2 = db::servers::join_server_db(&pool,id_server_2,id_user).await;

        //Check the result of the funtion
        let servers = db::servers::get_servers_by_user(&pool, id_user).await;
        let result = servers.unwrap();
        let first_server = (id_server, "Test_get_serv_by_user".to_string());
        let second_server = (id_server_2, "Test_get_serv_by_user_2".to_string());
        assert_eq!(result[0],first_server);
        assert_eq!(result[1],second_server);

        //Delete user
        let result = db::user::delete_user_db(&pool, id_user).await;
        let result = db::user::delete_user_db(&pool, id_user_2).await;


        //Delete server
        let result = db::servers::delete_server_db(&pool, id_server).await;
        let result = db::servers::delete_server_db(&pool, id_server_2).await;
        let result = db::servers::delete_server_db(&pool, id_server_3).await;


    }

    ///Test update server db
    #[tokio::test]
    async fn test_update_server_db() {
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
        let result = db::auth::create_user_db(&pool, "Sudo_update_server".to_string(),
        "sudo_update_server@sudo_update_server.com".to_string(),
        "sudo_update_server".to_string()).await;
        let id_user = result.unwrap() as i32;

        //Create server
        let serv_name = "Test_update_server".to_string();
        let server = db::servers::create_server_db(&pool, id_user, serv_name).await;
        let id_server = server.unwrap() as i32;

        //Test get server details
        let result = db::servers::get_server_details_db(&pool, id_server).await;
        let details = result.unwrap();
        let (name, member_count) = details;
        assert_eq!(name,"Test_update_server".to_string());

        //Update name
        let result = db::servers::update_server_db(&pool, id_server, "Updated".to_string()).await;

        //Test if updated
        let result = db::servers::get_server_details_db(&pool, id_server).await;
        let details = result.unwrap();
        let (name, member_count) = details;
        assert_eq!(name,"Updated".to_string());

        //Delete user
        let result = db::user::delete_user_db(&pool, id_user).await;

        //Delete server
        let result = db::servers::delete_server_db(&pool, id_server).await;


    }

    ///Test delete_server_members
    #[tokio::test]
    async fn test_delete_server_members() {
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
        let result = db::auth::create_user_db(&pool, "Sudo_delete_server_member".to_string(),
        "sudo_delete_server_member@sudo_delete_server_member.com".to_string(),
        "sudo_delete_server_member".to_string()).await;
        let id_user = result.unwrap() as i32;

        //Create server
        let serv_name = "Test_delete_member".to_string();
        let server = db::servers::create_server_db(&pool, id_user, serv_name).await;
        let id_server = server.unwrap() as i32;

        //Create a second user
        let result = db::auth::create_user_db(&pool, "Sudo_delete_server_member_2".to_string(),
        "sudo_delete_server_member_2@sudo_delete_server_member_2.com".to_string(),
        "sudo_delete_server_member_2".to_string()).await;
        let id_user_2 = result.unwrap() as i32;

        //User 2 join server
        let result = db::servers::join_server_db(&pool, id_server,id_user_2).await;


        //Check the result of the funtion delete server members 
        let server = db::servers::delete_server_members(&pool, id_server).await;
        assert!(server.is_ok(), "Function did not terminate correctly");
        
        let server = db::servers::list_server_members_db(&pool, id_server).await;
        assert!(server.is_ok(), "Function did not terminate correctly");
        let result = server.unwrap();
        assert_eq!(result.len(),0);


        //Delete user
        let result = db::user::delete_user_db(&pool, id_user).await;
        let result = db::user::delete_user_db(&pool, id_user_2).await;

        //Delete server
        let result = db::servers::delete_server_db(&pool, id_server).await;


    }

}