#[cfg(test)]
mod tests {
    use std::result;

    use sqlx::{mysql::MySqlPoolOptions};
    use grabuge::db::{self};
    use dotenvy;

    ///This file test the functions in user.rs and auth.rs

    ///Test the function create and delete user
    #[tokio::test]
    async fn test_create_delete_user() {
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
        let result = db::auth::create_user_db(&pool, "Sudo_create".to_string(),
        "sudo_create@sudo_create.com".to_string(),
        "sudo_create".to_string()).await;

        //Check If user was created
        assert!(result.is_ok(), "Function did not terminate correctly");
        let id_user = result.unwrap() as i32;
        assert!(db::user::user_exists(&pool, id_user).await.unwrap(),"User was not created");

        //Delete user and check if the function worked
        let result = db::user::delete_user_db(&pool, id_user).await;
        assert!(result.is_ok(), "Function did not terminate correctly");
        assert!(!db::user::user_exists(&pool, id_user).await.unwrap(),"User should not exist");

    }

    ///This function test the login function
    #[tokio::test]
    async fn test_login_user() {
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
        let result = db::auth::create_user_db(&pool, "Sudo_login".to_string(),
        "sudo_login@sudo_login.com".to_string(),
        "sudo_login".to_string()).await;
        let id_user = result.unwrap() as i32;

        //Check If we can retrieve the login info
        let result = db::auth::login_user_db(&pool, "sudo_login@sudo_login.com".to_string()).await;
        assert!(result.is_ok(), "Function did not terminate correctly");
        let password = result.unwrap();
        let (_id, hash) = password.unwrap();
        assert_eq!(hash,"sudo_login".to_string());

        //Delete user
        let result = db::user::delete_user_db(&pool, id_user).await;

    }

    ///Test the function get_user_session_db and check email exist
    #[tokio::test]
    async fn test_get_user_session_db() {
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
        let result = db::auth::create_user_db(&pool, "Sudo_user_session".to_string(),
        "sudo_user_session@sudo_user_session.com".to_string(),
        "sudo__user_session".to_string()).await;
        let id_user = result.unwrap() as i32;

        //Check if the emaill exist
        let email = "sudo_user_session@sudo_user_session.com".to_string();
        let result = db::auth::email_exists(&pool, &email).await;
        assert!(result.unwrap(),"Email does not exist");
        let email = "sudo_user_session@sudo.com".to_string();
        let result = db::auth::email_exists(&pool, &email).await;
        assert!(!result.unwrap(),"Email does exist");

        //Retrieve the data from get_user_session_db
        let result = db::user::get_user_session_db(&pool, id_user).await;
        let user_data = result.unwrap();
        assert_eq!(user_data.username,"Sudo_user_session".to_string());
        assert_eq!(user_data.email,"sudo_user_session@sudo_user_session.com".to_string());

        //Delete user
        let result = db::user::delete_user_db(&pool, id_user).await;

    }

    ///Test the function update_role_in_db and get role function in server
    #[tokio::test]
    async fn test_update_member_role_in_db() {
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
        let result = db::auth::create_user_db(&pool, "Sudo_update_role".to_string(),
        "sudo_update_role@sudo_update_role.com".to_string(),
        "sudo_update_role".to_string()).await;
        let id_user = result.unwrap() as i32;

        //Create a second user
        let result = db::auth::create_user_db(&pool, "Sudo_update_role_2".to_string(),
        "sudo_update_role_2@sudo_update_role_2.com".to_string(),
        "sudo_update_role_2".to_string()).await;
        let id_user_2 = result.unwrap() as i32;

        //Create server
        let serv_name = "Test_update_role".to_string();
        let server = db::servers::create_server_db(&pool, id_user, serv_name).await;
        let id_server = server.unwrap() as i32;

        //User 2 join server
        let result = db::servers::join_server_db(&pool, id_server,id_user_2).await;

        //get roles
        let result = db::servers::get_user_role(&pool, id_user,id_server).await;
        let role = result.unwrap();

        let result_2 = db::servers::get_user_role(&pool, id_user_2,id_server).await;
        let role_2 = result_2.unwrap();
        assert_eq!(role_2,"member".to_string());

        //Update role
        let role = "admin".to_string();
        let result = db::user::update_member_role_in_db(&pool, id_server, id_user_2, &role).await;

        //get updated role
        let result_updated = db::servers::get_user_role(&pool, id_user_2,id_server).await;
        let role_updated = result_updated.unwrap();
        assert_eq!(role_updated,"admin".to_string());


        //Delete user
        let result = db::user::delete_user_db(&pool, id_user).await;
        let result = db::user::delete_user_db(&pool, id_user_2).await;

        //Delete server
        let result = db::servers::delete_server_db(&pool, id_server).await;

    }
}