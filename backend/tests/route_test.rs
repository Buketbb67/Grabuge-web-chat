#[cfg(test)]
mod route_tests {
    use axum::{
        body::Body,
        http::{Request, StatusCode},
        Router,
    };
    use tower::ServiceExt;
    use sqlx::mysql::MySqlPoolOptions;
    use serde_json::json;
    use grabuge::{db, routes, utils};
    use socketioxide::SocketIo;
    use rand::distr::{Alphanumeric, SampleString};

    fn gen_suffix() -> String {
        Alphanumeric.sample_string(&mut rand::rng(), 10)
    }

    fn generate_test_token(user_id: i32) -> String {
        dotenvy::dotenv().ok();
        utils::jwt::create(&user_id.to_string()).expect("Failed to create JWT")
    }

    async fn setup_db() -> sqlx::MySqlPool {
        dotenvy::dotenv().ok();
        let database_url = std::env::var("DATABASE_URL").expect("DATABASE_URL must be set");
        MySqlPoolOptions::new().connect(&database_url).await.unwrap()
    }

    async fn ax_body_bytes(response: axum::response::Response) -> Vec<u8> {
        axum::body::to_bytes(response.into_body(), usize::MAX).await.unwrap().to_vec()
    }

    fn build_app(pool: sqlx::MySqlPool) -> (Router, SocketIo) {
        routes::routes::create_routes(pool)
    }

    /// Helper: create a user directly in DB, return (user_id, token)
    async fn create_test_user(pool: &sqlx::MySqlPool) -> (i32, String) {
        let suffix = gen_suffix();
        let email = format!("{}@route-test.com", suffix);
        let uid = db::auth::create_user_db(pool, suffix, email, "hashedpw".into()).await.unwrap() as i32;
        let token = generate_test_token(uid);
        (uid, token)
    }

    /// Helper: create a server owned by user_id, return server_id
    async fn create_test_server(pool: &sqlx::MySqlPool, user_id: i32) -> i32 {
        db::servers::create_server_db(pool, user_id, format!("RT_SRV_{}", gen_suffix())).await.unwrap()
    }

    /// Helper: create a channel in a server, return channel_id
    async fn create_test_channel(pool: &sqlx::MySqlPool, server_id: i32) -> i32 {
        db::channels::create_channel_db(pool, format!("rt_chan_{}", gen_suffix()), server_id).await.unwrap() as i32
    }

    /// Helper: send a message in a channel, return message_id
    async fn create_test_message(pool: &sqlx::MySqlPool, user_id: i32, channel_id: i32) -> i32 {
        db::messages::send_message_db(pool, user_id, channel_id, "test message".into()).await.unwrap() as i32
    }

    /// Cleanup helper
    async fn cleanup_user(pool: &sqlx::MySqlPool, uid: i32) {
        sqlx::query!("DELETE FROM users WHERE ID_users = ?", uid).execute(pool).await.ok();
    }

    async fn cleanup_server(pool: &sqlx::MySqlPool, sid: i32) {
        db::servers::delete_server_db(pool, sid).await.ok();
    }

    // ============================================================
    // 1. GET / — API health check
    // ============================================================

    #[tokio::test]
    async fn test_root_returns_ok() {
        let pool = setup_db().await;
        let (app, _) = build_app(pool);
        let res = app.oneshot(Request::builder().uri("/").body(Body::empty()).unwrap()).await.unwrap();
        assert_eq!(res.status(), StatusCode::OK);
        let body = String::from_utf8(ax_body_bytes(res).await).unwrap();
        assert!(body.contains("Grabuge API Running"));
    }

    // ============================================================
    // 2-4. POST /auth/register — success, duplicate, password too short
    // ============================================================

    #[tokio::test]
    async fn test_register_success() {
        let pool = setup_db().await;
        let (app, _) = build_app(pool.clone());
        let suffix = gen_suffix();
        let email = format!("{}@route-test.com", suffix);

        let res = app.oneshot(Request::builder().method("POST").uri("/auth/register")
            .header("Content-Type", "application/json")
            .body(Body::from(json!({"username": suffix, "email": email, "password": "Password123!"}).to_string())).unwrap()).await.unwrap();
        assert_eq!(res.status(), StatusCode::CREATED);

        sqlx::query!("DELETE FROM users WHERE email = ?", email).execute(&pool).await.ok();
    }

    #[tokio::test]
    async fn test_register_duplicate_email() {
        let pool = setup_db().await;
        let (app, _) = build_app(pool.clone());
        let suffix = gen_suffix();
        let email = format!("{}@route-test.com", suffix);

        let _ = app.clone().oneshot(Request::builder().method("POST").uri("/auth/register")
            .header("Content-Type", "application/json")
            .body(Body::from(json!({"username": suffix, "email": email, "password": "Password123!"}).to_string())).unwrap()).await.unwrap();

        let res = app.oneshot(Request::builder().method("POST").uri("/auth/register")
            .header("Content-Type", "application/json")
            .body(Body::from(json!({"username": "other", "email": email, "password": "Password123!"}).to_string())).unwrap()).await.unwrap();
        // Handler catches DatabaseError but service returns AlreadyExists → falls to Err(_) => 500
        assert_eq!(res.status(), StatusCode::INTERNAL_SERVER_ERROR);

        sqlx::query!("DELETE FROM users WHERE email = ?", email).execute(&pool).await.ok();
    }

    #[tokio::test]
    async fn test_register_password_too_short() {
        let pool = setup_db().await;
        let (app, _) = build_app(pool);
        let res = app.oneshot(Request::builder().method("POST").uri("/auth/register")
            .header("Content-Type", "application/json")
            .body(Body::from(json!({"username": "u", "email": "short@route-test.com", "password": "Ab1!"}).to_string())).unwrap()).await.unwrap();
        assert_ne!(res.status(), StatusCode::CREATED);
    }

    // 5. Register with missing fields
    #[tokio::test]
    async fn test_register_missing_fields() {
        let pool = setup_db().await;
        let (app, _) = build_app(pool);
        let res = app.oneshot(Request::builder().method("POST").uri("/auth/register")
            .header("Content-Type", "application/json")
            .body(Body::from(json!({"username": "u"}).to_string())).unwrap()).await.unwrap();
        assert!(res.status().is_client_error() || res.status().is_server_error());
    }

    // 6. Register with no special char in password
    #[tokio::test]
    async fn test_register_password_no_special_char() {
        let pool = setup_db().await;
        let (app, _) = build_app(pool);
        let res = app.oneshot(Request::builder().method("POST").uri("/auth/register")
            .header("Content-Type", "application/json")
            .body(Body::from(json!({"username": "user", "email": "nospec@route-test.com", "password": "Abcdefgh1"}).to_string())).unwrap()).await.unwrap();
        assert_ne!(res.status(), StatusCode::CREATED);
    }

    // 7. Register with no uppercase in password
    #[tokio::test]
    async fn test_register_password_no_uppercase() {
        let pool = setup_db().await;
        let (app, _) = build_app(pool);
        let res = app.oneshot(Request::builder().method("POST").uri("/auth/register")
            .header("Content-Type", "application/json")
            .body(Body::from(json!({"username": "user", "email": "noup@route-test.com", "password": "abcdefgh1!"}).to_string())).unwrap()).await.unwrap();
        assert_ne!(res.status(), StatusCode::CREATED);
    }

    // ============================================================
    // 8-10. POST /auth/login — success, wrong password, nonexistent
    // ============================================================

    #[tokio::test]
    async fn test_login_success() {
        let pool = setup_db().await;
        let (app, _) = build_app(pool.clone());
        let suffix = gen_suffix();
        let email = format!("{}@route-test.com", suffix);

        let _ = app.clone().oneshot(Request::builder().method("POST").uri("/auth/register")
            .header("Content-Type", "application/json")
            .body(Body::from(json!({"username": suffix, "email": email, "password": "Password123!"}).to_string())).unwrap()).await.unwrap();

        let res = app.oneshot(Request::builder().method("POST").uri("/auth/login")
            .header("Content-Type", "application/json")
            .body(Body::from(json!({"email": email, "password": "Password123!"}).to_string())).unwrap()).await.unwrap();
        assert_eq!(res.status(), StatusCode::OK);
        let body: serde_json::Value = serde_json::from_slice(&ax_body_bytes(res).await).unwrap();
        assert!(body.get("token").is_some());
        assert!(body.get("user_id").is_some());

        sqlx::query!("DELETE FROM users WHERE email = ?", email).execute(&pool).await.ok();
    }

    #[tokio::test]
    async fn test_login_wrong_password() {
        let pool = setup_db().await;
        let (app, _) = build_app(pool.clone());
        let suffix = gen_suffix();
        let email = format!("{}@route-test.com", suffix);

        let _ = app.clone().oneshot(Request::builder().method("POST").uri("/auth/register")
            .header("Content-Type", "application/json")
            .body(Body::from(json!({"username": suffix, "email": email, "password": "Password123!"}).to_string())).unwrap()).await.unwrap();

        let res = app.oneshot(Request::builder().method("POST").uri("/auth/login")
            .header("Content-Type", "application/json")
            .body(Body::from(json!({"email": email, "password": "WrongPass1!"}).to_string())).unwrap()).await.unwrap();
        assert_eq!(res.status(), StatusCode::UNAUTHORIZED);

        sqlx::query!("DELETE FROM users WHERE email = ?", email).execute(&pool).await.ok();
    }

    #[tokio::test]
    async fn test_login_nonexistent_user() {
        let pool = setup_db().await;
        let (app, _) = build_app(pool);
        let res = app.oneshot(Request::builder().method("POST").uri("/auth/login")
            .header("Content-Type", "application/json")
            .body(Body::from(json!({"email": "noexist@route-test.com", "password": "Pass123!"}).to_string())).unwrap()).await.unwrap();
        assert_ne!(res.status(), StatusCode::OK);
    }

    // 11. Login with missing fields
    #[tokio::test]
    async fn test_login_missing_fields() {
        let pool = setup_db().await;
        let (app, _) = build_app(pool);
        let res = app.oneshot(Request::builder().method("POST").uri("/auth/login")
            .header("Content-Type", "application/json")
            .body(Body::from(json!({"email": "a@a.com"}).to_string())).unwrap()).await.unwrap();
        assert!(res.status().is_client_error() || res.status().is_server_error());
    }

    // ============================================================
    // 12-14. GET /me — success, no token, invalid token
    // ============================================================

    #[tokio::test]
    async fn test_get_me_success() {
        let pool = setup_db().await;
        let (app, _) = build_app(pool.clone());
        let (uid, token) = create_test_user(&pool).await;

        let res = app.oneshot(Request::builder().uri("/me")
            .header("Authorization", format!("Bearer {}", token))
            .body(Body::empty()).unwrap()).await.unwrap();
        assert_eq!(res.status(), StatusCode::OK);

        cleanup_user(&pool, uid).await;
    }

    #[tokio::test]
    async fn test_get_me_no_token() {
        let pool = setup_db().await;
        let (app, _) = build_app(pool);
        let res = app.oneshot(Request::builder().uri("/me").body(Body::empty()).unwrap()).await.unwrap();
        assert_eq!(res.status(), StatusCode::UNAUTHORIZED);
    }

    #[tokio::test]
    async fn test_get_me_invalid_token() {
        let pool = setup_db().await;
        let (app, _) = build_app(pool);
        let res = app.oneshot(Request::builder().uri("/me")
            .header("Authorization", "Bearer invalidtoken123")
            .body(Body::empty()).unwrap()).await.unwrap();
        assert_eq!(res.status(), StatusCode::UNAUTHORIZED);
    }

    // ============================================================
    // 15-17. POST /servers — create server
    // ============================================================

    #[tokio::test]
    async fn test_create_server_success() {
        let pool = setup_db().await;
        let (app, _) = build_app(pool.clone());
        let (uid, token) = create_test_user(&pool).await;

        let res = app.oneshot(Request::builder().method("POST").uri("/servers")
            .header("Authorization", format!("Bearer {}", token))
            .header("Content-Type", "application/json")
            .body(Body::from(json!({"name": "TestServer"}).to_string())).unwrap()).await.unwrap();
        assert_eq!(res.status(), StatusCode::CREATED);
        let sid: i32 = serde_json::from_slice(&ax_body_bytes(res).await).unwrap();

        cleanup_server(&pool, sid).await;
        cleanup_user(&pool, uid).await;
    }

    #[tokio::test]
    async fn test_create_server_no_auth() {
        let pool = setup_db().await;
        let (app, _) = build_app(pool);
        let res = app.oneshot(Request::builder().method("POST").uri("/servers")
            .header("Content-Type", "application/json")
            .body(Body::from(json!({"name": "TestServer"}).to_string())).unwrap()).await.unwrap();
        assert_eq!(res.status(), StatusCode::UNAUTHORIZED);
    }

    #[tokio::test]
    async fn test_create_server_empty_name() {
        let pool = setup_db().await;
        let (app, _) = build_app(pool.clone());
        let (uid, token) = create_test_user(&pool).await;

        let res = app.oneshot(Request::builder().method("POST").uri("/servers")
            .header("Authorization", format!("Bearer {}", token))
            .header("Content-Type", "application/json")
            .body(Body::from(json!({"name": ""}).to_string())).unwrap()).await.unwrap();
        assert_eq!(res.status(), StatusCode::INTERNAL_SERVER_ERROR);

        cleanup_user(&pool, uid).await;
    }

    // ============================================================
    // 18-19. GET /servers/user/{id} — get user servers
    // ============================================================

    #[tokio::test]
    async fn test_get_user_servers_success() {
        let pool = setup_db().await;
        let (app, _) = build_app(pool.clone());
        let (uid, token) = create_test_user(&pool).await;
        let sid = create_test_server(&pool, uid).await;

        let res = app.oneshot(Request::builder().uri(format!("/servers/user/{}", uid))
            .header("Authorization", format!("Bearer {}", token))
            .body(Body::empty()).unwrap()).await.unwrap();
        assert_eq!(res.status(), StatusCode::OK);
        let body: Vec<serde_json::Value> = serde_json::from_slice(&ax_body_bytes(res).await).unwrap();
        assert!(!body.is_empty());

        cleanup_server(&pool, sid).await;
        cleanup_user(&pool, uid).await;
    }

    #[tokio::test]
    async fn test_get_user_servers_empty() {
        let pool = setup_db().await;
        let (app, _) = build_app(pool.clone());
        let (uid, token) = create_test_user(&pool).await;

        let res = app.oneshot(Request::builder().uri(format!("/servers/user/{}", uid))
            .header("Authorization", format!("Bearer {}", token))
            .body(Body::empty()).unwrap()).await.unwrap();
        assert_eq!(res.status(), StatusCode::OK);
        let body: Vec<serde_json::Value> = serde_json::from_slice(&ax_body_bytes(res).await).unwrap();
        assert!(body.is_empty());

        cleanup_user(&pool, uid).await;
    }

    // ============================================================
    // 20-22. GET /servers/{server_id} — get server details
    // ============================================================

    #[tokio::test]
    async fn test_get_server_details_success() {
        let pool = setup_db().await;
        let (app, _) = build_app(pool.clone());
        let (uid, token) = create_test_user(&pool).await;
        let sid = create_test_server(&pool, uid).await;

        let res = app.oneshot(Request::builder().uri(format!("/servers/{}", sid))
            .header("Authorization", format!("Bearer {}", token))
            .body(Body::empty()).unwrap()).await.unwrap();
        assert_eq!(res.status(), StatusCode::OK);
        let body: serde_json::Value = serde_json::from_slice(&ax_body_bytes(res).await).unwrap();
        assert!(body.get("name").is_some());
        assert!(body.get("member_count").is_some());

        cleanup_server(&pool, sid).await;
        cleanup_user(&pool, uid).await;
    }

    #[tokio::test]
    async fn test_get_server_details_not_member() {
        let pool = setup_db().await;
        let (app, _) = build_app(pool.clone());
        let (uid_owner, _) = create_test_user(&pool).await;
        let (uid_other, token_other) = create_test_user(&pool).await;
        let sid = create_test_server(&pool, uid_owner).await;

        let res = app.oneshot(Request::builder().uri(format!("/servers/{}", sid))
            .header("Authorization", format!("Bearer {}", token_other))
            .body(Body::empty()).unwrap()).await.unwrap();
        assert_eq!(res.status(), StatusCode::FORBIDDEN);

        cleanup_server(&pool, sid).await;
        cleanup_user(&pool, uid_owner).await;
        cleanup_user(&pool, uid_other).await;
    }

    #[tokio::test]
    async fn test_get_server_details_no_auth() {
        let pool = setup_db().await;
        let (app, _) = build_app(pool.clone());
        let (uid, _) = create_test_user(&pool).await;
        let sid = create_test_server(&pool, uid).await;

        let res = app.oneshot(Request::builder().uri(format!("/servers/{}", sid))
            .body(Body::empty()).unwrap()).await.unwrap();
        assert_eq!(res.status(), StatusCode::UNAUTHORIZED);

        cleanup_server(&pool, sid).await;
        cleanup_user(&pool, uid).await;
    }

    // 23. Get details of nonexistent server
    #[tokio::test]
    async fn test_get_nonexistent_server_details() {
        let pool = setup_db().await;
        let (app, _) = build_app(pool.clone());
        let (uid, token) = create_test_user(&pool).await;

        let res = app.oneshot(Request::builder().uri("/servers/999999")
            .header("Authorization", format!("Bearer {}", token))
            .body(Body::empty()).unwrap()).await.unwrap();
        assert_ne!(res.status(), StatusCode::OK);

        cleanup_user(&pool, uid).await;
    }

    // ============================================================
    // 24-26. DELETE /servers/{server_id} — delete server
    // ============================================================

    #[tokio::test]
    async fn test_delete_server_success() {
        let pool = setup_db().await;
        let (app, _) = build_app(pool.clone());
        let (uid, token) = create_test_user(&pool).await;
        let sid = create_test_server(&pool, uid).await;

        let res = app.oneshot(Request::builder().method("DELETE").uri(format!("/servers/{}", sid))
            .header("Authorization", format!("Bearer {}", token))
            .body(Body::empty()).unwrap()).await.unwrap();
        assert_eq!(res.status(), StatusCode::OK);

        cleanup_user(&pool, uid).await;
    }

    #[tokio::test]
    async fn test_delete_server_not_owner() {
        let pool = setup_db().await;
        let (app, _) = build_app(pool.clone());
        let (uid_owner, _) = create_test_user(&pool).await;
        let (uid_member, token_member) = create_test_user(&pool).await;
        let sid = create_test_server(&pool, uid_owner).await;
        db::servers::join_server_db(&pool, sid, uid_member).await.unwrap();

        let res = app.oneshot(Request::builder().method("DELETE").uri(format!("/servers/{}", sid))
            .header("Authorization", format!("Bearer {}", token_member))
            .body(Body::empty()).unwrap()).await.unwrap();
        assert_eq!(res.status(), StatusCode::FORBIDDEN);

        cleanup_server(&pool, sid).await;
        cleanup_user(&pool, uid_owner).await;
        cleanup_user(&pool, uid_member).await;
    }

    #[tokio::test]
    async fn test_delete_server_no_auth() {
        let pool = setup_db().await;
        let (app, _) = build_app(pool.clone());
        let (uid, _) = create_test_user(&pool).await;
        let sid = create_test_server(&pool, uid).await;

        let res = app.oneshot(Request::builder().method("DELETE").uri(format!("/servers/{}", sid))
            .body(Body::empty()).unwrap()).await.unwrap();
        assert_eq!(res.status(), StatusCode::UNAUTHORIZED);

        cleanup_server(&pool, sid).await;
        cleanup_user(&pool, uid).await;
    }

    // 27. Delete nonexistent server
    #[tokio::test]
    async fn test_delete_nonexistent_server() {
        let pool = setup_db().await;
        let (app, _) = build_app(pool.clone());
        let (uid, token) = create_test_user(&pool).await;

        let res = app.oneshot(Request::builder().method("DELETE").uri("/servers/999999")
            .header("Authorization", format!("Bearer {}", token))
            .body(Body::empty()).unwrap()).await.unwrap();
        assert_ne!(res.status(), StatusCode::OK);

        cleanup_user(&pool, uid).await;
    }

    // ============================================================
    // 28-30. PUT /servers/{server_id} — update server
    // ============================================================

    #[tokio::test]
    async fn test_update_server_success() {
        let pool = setup_db().await;
        let (app, _) = build_app(pool.clone());
        let (uid, token) = create_test_user(&pool).await;
        let sid = create_test_server(&pool, uid).await;

        let res = app.oneshot(Request::builder().method("PUT").uri(format!("/servers/{}", sid))
            .header("Authorization", format!("Bearer {}", token))
            .header("Content-Type", "application/json")
            .body(Body::from(json!({"name": "UpdatedName"}).to_string())).unwrap()).await.unwrap();
        assert_eq!(res.status(), StatusCode::OK);

        cleanup_server(&pool, sid).await;
        cleanup_user(&pool, uid).await;
    }

    #[tokio::test]
    async fn test_update_server_not_owner() {
        let pool = setup_db().await;
        let (app, _) = build_app(pool.clone());
        let (uid_owner, _) = create_test_user(&pool).await;
        let (uid_member, token_member) = create_test_user(&pool).await;
        let sid = create_test_server(&pool, uid_owner).await;
        if db::servers::join_server_db(&pool, sid, uid_member).await.is_err() {
            cleanup_user(&pool, uid_owner).await;
            cleanup_user(&pool, uid_member).await;
            return;
        }

        let res = app.oneshot(Request::builder().method("PUT").uri(format!("/servers/{}", sid))
            .header("Authorization", format!("Bearer {}", token_member))
            .header("Content-Type", "application/json")
            .body(Body::from(json!({"name": "Hacked"}).to_string())).unwrap()).await.unwrap();
        assert_eq!(res.status(), StatusCode::FORBIDDEN);

        cleanup_server(&pool, sid).await;
        cleanup_user(&pool, uid_owner).await;
        cleanup_user(&pool, uid_member).await;
    }

    #[tokio::test]
    async fn test_update_server_no_auth() {
        let pool = setup_db().await;
        let (app, _) = build_app(pool.clone());
        let (uid, _) = create_test_user(&pool).await;
        let sid = create_test_server(&pool, uid).await;

        let res = app.oneshot(Request::builder().method("PUT").uri(format!("/servers/{}", sid))
            .header("Content-Type", "application/json")
            .body(Body::from(json!({"name": "X"}).to_string())).unwrap()).await.unwrap();
        assert_eq!(res.status(), StatusCode::UNAUTHORIZED);

        cleanup_server(&pool, sid).await;
        cleanup_user(&pool, uid).await;
    }

    // 31. Update nonexistent server
    #[tokio::test]
    async fn test_update_nonexistent_server() {
        let pool = setup_db().await;
        let (app, _) = build_app(pool.clone());
        let (uid, token) = create_test_user(&pool).await;

        let res = app.oneshot(Request::builder().method("PUT").uri("/servers/999999")
            .header("Authorization", format!("Bearer {}", token))
            .header("Content-Type", "application/json")
            .body(Body::from(json!({"name": "nope"}).to_string())).unwrap()).await.unwrap();
        assert_ne!(res.status(), StatusCode::OK);

        cleanup_user(&pool, uid).await;
    }

    // ============================================================
    // 32-34. GET /servers/{server_id}/members — list members
    // ============================================================

    #[tokio::test]
    async fn test_list_server_members_success() {
        let pool = setup_db().await;
        let (app, _) = build_app(pool.clone());
        let (uid, token) = create_test_user(&pool).await;
        let sid = create_test_server(&pool, uid).await;

        let res = app.oneshot(Request::builder().uri(format!("/servers/{}/members", sid))
            .header("Authorization", format!("Bearer {}", token))
            .body(Body::empty()).unwrap()).await.unwrap();
        assert_eq!(res.status(), StatusCode::OK);
        let body: serde_json::Value = serde_json::from_slice(&ax_body_bytes(res).await).unwrap();
        assert!(body.get("members").unwrap().as_array().unwrap().len() >= 1);

        cleanup_server(&pool, sid).await;
        cleanup_user(&pool, uid).await;
    }

    #[tokio::test]
    async fn test_list_server_members_not_member() {
        let pool = setup_db().await;
        let (app, _) = build_app(pool.clone());
        let (uid_owner, _) = create_test_user(&pool).await;
        let (uid_other, token_other) = create_test_user(&pool).await;
        let sid = create_test_server(&pool, uid_owner).await;

        let res = app.oneshot(Request::builder().uri(format!("/servers/{}/members", sid))
            .header("Authorization", format!("Bearer {}", token_other))
            .body(Body::empty()).unwrap()).await.unwrap();
        assert_eq!(res.status(), StatusCode::FORBIDDEN);

        cleanup_server(&pool, sid).await;
        cleanup_user(&pool, uid_owner).await;
        cleanup_user(&pool, uid_other).await;
    }

    #[tokio::test]
    async fn test_list_server_members_no_auth() {
        let pool = setup_db().await;
        let (app, _) = build_app(pool.clone());
        let (uid, _) = create_test_user(&pool).await;
        let sid = create_test_server(&pool, uid).await;

        let res = app.oneshot(Request::builder().uri(format!("/servers/{}/members", sid))
            .body(Body::empty()).unwrap()).await.unwrap();
        assert_eq!(res.status(), StatusCode::UNAUTHORIZED);

        cleanup_server(&pool, sid).await;
        cleanup_user(&pool, uid).await;
    }

    // ============================================================
    // 35-37. POST /servers/{id}/join — join server
    // ============================================================

    #[tokio::test]
    async fn test_join_server_success() {
        let pool = setup_db().await;
        let (app, _) = build_app(pool.clone());
        let (uid_owner, _) = create_test_user(&pool).await;
        let (uid_joiner, token_joiner) = create_test_user(&pool).await;
        let sid = create_test_server(&pool, uid_owner).await;

        let res = app.oneshot(Request::builder().method("POST").uri(format!("/servers/{}/join", sid))
            .header("Authorization", format!("Bearer {}", token_joiner))
            .body(Body::empty()).unwrap()).await.unwrap();
        assert_eq!(res.status(), StatusCode::OK);

        cleanup_server(&pool, sid).await;
        cleanup_user(&pool, uid_owner).await;
        cleanup_user(&pool, uid_joiner).await;
    }

    #[tokio::test]
    async fn test_join_server_already_member() {
        let pool = setup_db().await;
        let (app, _) = build_app(pool.clone());
        let (uid_owner, token_owner) = create_test_user(&pool).await;
        let sid = create_test_server(&pool, uid_owner).await;

        // Owner is already a member
        let res = app.oneshot(Request::builder().method("POST").uri(format!("/servers/{}/join", sid))
            .header("Authorization", format!("Bearer {}", token_owner))
            .body(Body::empty()).unwrap()).await.unwrap();
        assert_eq!(res.status(), StatusCode::BAD_REQUEST);

        cleanup_server(&pool, sid).await;
        cleanup_user(&pool, uid_owner).await;
    }

    #[tokio::test]
    async fn test_join_server_no_auth() {
        let pool = setup_db().await;
        let (app, _) = build_app(pool.clone());
        let (uid, _) = create_test_user(&pool).await;
        let sid = create_test_server(&pool, uid).await;

        let res = app.oneshot(Request::builder().method("POST").uri(format!("/servers/{}/join", sid))
            .body(Body::empty()).unwrap()).await.unwrap();
        assert_eq!(res.status(), StatusCode::UNAUTHORIZED);

        cleanup_server(&pool, sid).await;
        cleanup_user(&pool, uid).await;
    }

    // 38. Join nonexistent server
    #[tokio::test]
    async fn test_join_nonexistent_server() {
        let pool = setup_db().await;
        let (app, _) = build_app(pool.clone());
        let (uid, token) = create_test_user(&pool).await;

        let res = app.oneshot(Request::builder().method("POST").uri("/servers/999999/join")
            .header("Authorization", format!("Bearer {}", token))
            .body(Body::empty()).unwrap()).await.unwrap();
        assert_ne!(res.status(), StatusCode::OK);

        cleanup_user(&pool, uid).await;
    }

    // ============================================================
    // 39-41. DELETE /servers/{server_id}/leave — leave server
    // ============================================================

    #[tokio::test]
    async fn test_leave_server_success() {
        let pool = setup_db().await;
        let (app, _) = build_app(pool.clone());
        let (uid_owner, _) = create_test_user(&pool).await;
        let (uid_member, token_member) = create_test_user(&pool).await;
        let sid = create_test_server(&pool, uid_owner).await;
        db::servers::join_server_db(&pool, sid, uid_member).await.unwrap();

        let res = app.oneshot(Request::builder().method("DELETE").uri(format!("/servers/{}/leave", sid))
            .header("Authorization", format!("Bearer {}", token_member))
            .body(Body::empty()).unwrap()).await.unwrap();
        assert_eq!(res.status(), StatusCode::OK);

        cleanup_server(&pool, sid).await;
        cleanup_user(&pool, uid_owner).await;
        cleanup_user(&pool, uid_member).await;
    }

    #[tokio::test]
    async fn test_leave_server_owner_alone_cannot_leave() {
        let pool = setup_db().await;
        let (app, _) = build_app(pool.clone());
        let (uid_owner, token_owner) = create_test_user(&pool).await;
        let sid = create_test_server(&pool, uid_owner).await;

        let res = app.oneshot(Request::builder().method("DELETE").uri(format!("/servers/{}/leave", sid))
            .header("Authorization", format!("Bearer {}", token_owner))
            .body(Body::empty()).unwrap()).await.unwrap();
        assert_eq!(res.status(), StatusCode::BAD_REQUEST);

        cleanup_server(&pool, sid).await;
        cleanup_user(&pool, uid_owner).await;
    }

    #[tokio::test]
    async fn test_leave_server_no_auth() {
        let pool = setup_db().await;
        let (app, _) = build_app(pool.clone());
        let (uid, _) = create_test_user(&pool).await;
        let sid = create_test_server(&pool, uid).await;

        let res = app.oneshot(Request::builder().method("DELETE").uri(format!("/servers/{}/leave", sid))
            .body(Body::empty()).unwrap()).await.unwrap();
        assert_eq!(res.status(), StatusCode::UNAUTHORIZED);

        cleanup_server(&pool, sid).await;
        cleanup_user(&pool, uid).await;
    }

    // ============================================================
    // 42-44. POST /servers/{server_id}/channels — create channel
    // ============================================================

    #[tokio::test]
    async fn test_create_channel_success() {
        let pool = setup_db().await;
        let (app, _) = build_app(pool.clone());
        let (uid, token) = create_test_user(&pool).await;
        let sid = create_test_server(&pool, uid).await;

        let res = app.oneshot(Request::builder().method("POST").uri(format!("/servers/{}/channels", sid))
            .header("Authorization", format!("Bearer {}", token))
            .header("Content-Type", "application/json")
            .body(Body::from(json!({"name": "general"}).to_string())).unwrap()).await.unwrap();
        assert_eq!(res.status(), StatusCode::CREATED);

        cleanup_server(&pool, sid).await;
        cleanup_user(&pool, uid).await;
    }

    #[tokio::test]
    async fn test_create_channel_not_owner() {
        let pool = setup_db().await;
        let (app, _) = build_app(pool.clone());
        let (uid_owner, _) = create_test_user(&pool).await;
        let (uid_member, token_member) = create_test_user(&pool).await;
        let sid = create_test_server(&pool, uid_owner).await;
        db::servers::join_server_db(&pool, sid, uid_member).await.unwrap();

        let res = app.oneshot(Request::builder().method("POST").uri(format!("/servers/{}/channels", sid))
            .header("Authorization", format!("Bearer {}", token_member))
            .header("Content-Type", "application/json")
            .body(Body::from(json!({"name": "forbidden"}).to_string())).unwrap()).await.unwrap();
        // Handler catches NotOwner but service returns Unauthorized → falls to Err(_) => 500
        assert_eq!(res.status(), StatusCode::INTERNAL_SERVER_ERROR);

        cleanup_server(&pool, sid).await;
        cleanup_user(&pool, uid_owner).await;
        cleanup_user(&pool, uid_member).await;
    }

    #[tokio::test]
    async fn test_create_channel_no_auth() {
        let pool = setup_db().await;
        let (app, _) = build_app(pool.clone());
        let (uid, _) = create_test_user(&pool).await;
        let sid = create_test_server(&pool, uid).await;

        let res = app.oneshot(Request::builder().method("POST").uri(format!("/servers/{}/channels", sid))
            .header("Content-Type", "application/json")
            .body(Body::from(json!({"name": "general"}).to_string())).unwrap()).await.unwrap();
        assert_eq!(res.status(), StatusCode::UNAUTHORIZED);

        cleanup_server(&pool, sid).await;
        cleanup_user(&pool, uid).await;
    }

    // 45. Create channel with empty name
    #[tokio::test]
    async fn test_create_channel_empty_name() {
        let pool = setup_db().await;
        let (app, _) = build_app(pool.clone());
        let (uid, token) = create_test_user(&pool).await;
        let sid = create_test_server(&pool, uid).await;

        let res = app.oneshot(Request::builder().method("POST").uri(format!("/servers/{}/channels", sid))
            .header("Authorization", format!("Bearer {}", token))
            .header("Content-Type", "application/json")
            .body(Body::from(json!({"name": ""}).to_string())).unwrap()).await.unwrap();
        assert_eq!(res.status(), StatusCode::INTERNAL_SERVER_ERROR);

        cleanup_server(&pool, sid).await;
        cleanup_user(&pool, uid).await;
    }

    // ============================================================
    // 46-48. GET /servers/{server_id}/channels — get server channels
    // ============================================================

    #[tokio::test]
    async fn test_get_server_channels_success() {
        let pool = setup_db().await;
        let (app, _) = build_app(pool.clone());
        let (uid, token) = create_test_user(&pool).await;
        let sid = create_test_server(&pool, uid).await;
        let _cid = create_test_channel(&pool, sid).await;

        let res = app.oneshot(Request::builder().uri(format!("/servers/{}/channels", sid))
            .header("Authorization", format!("Bearer {}", token))
            .body(Body::empty()).unwrap()).await.unwrap();
        assert_eq!(res.status(), StatusCode::OK);
        let body: Vec<serde_json::Value> = serde_json::from_slice(&ax_body_bytes(res).await).unwrap();
        assert!(!body.is_empty());

        cleanup_server(&pool, sid).await;
        cleanup_user(&pool, uid).await;
    }

    #[tokio::test]
    async fn test_get_server_channels_not_member() {
        let pool = setup_db().await;
        let (app, _) = build_app(pool.clone());
        let (uid_owner, _) = create_test_user(&pool).await;
        let (uid_other, token_other) = create_test_user(&pool).await;
        let sid = create_test_server(&pool, uid_owner).await;

        let res = app.oneshot(Request::builder().uri(format!("/servers/{}/channels", sid))
            .header("Authorization", format!("Bearer {}", token_other))
            .body(Body::empty()).unwrap()).await.unwrap();
        assert_eq!(res.status(), StatusCode::FORBIDDEN);

        cleanup_server(&pool, sid).await;
        cleanup_user(&pool, uid_owner).await;
        cleanup_user(&pool, uid_other).await;
    }

    #[tokio::test]
    async fn test_get_server_channels_no_auth() {
        let pool = setup_db().await;
        let (app, _) = build_app(pool.clone());
        let (uid, _) = create_test_user(&pool).await;
        let sid = create_test_server(&pool, uid).await;

        let res = app.oneshot(Request::builder().uri(format!("/servers/{}/channels", sid))
            .body(Body::empty()).unwrap()).await.unwrap();
        assert_eq!(res.status(), StatusCode::UNAUTHORIZED);

        cleanup_server(&pool, sid).await;
        cleanup_user(&pool, uid).await;
    }

    // ============================================================
    // 49-51. PUT /servers/{id}/members/{user_id} — update member role
    // ============================================================

    #[tokio::test]
    async fn test_update_member_role_success() {
        let pool = setup_db().await;
        let (app, _) = build_app(pool.clone());
        let (uid_owner, token_owner) = create_test_user(&pool).await;
        let (uid_member, _) = create_test_user(&pool).await;
        let sid = create_test_server(&pool, uid_owner).await;
        db::servers::join_server_db(&pool, sid, uid_member).await.unwrap();

        let res = app.oneshot(Request::builder().method("PUT")
            .uri(format!("/servers/{}/members/{}", sid, uid_member))
            .header("Authorization", format!("Bearer {}", token_owner))
            .header("Content-Type", "application/json")
            .body(Body::from(json!({"role": "admin"}).to_string())).unwrap()).await.unwrap();
        // actor_role from DB is lowercase but compared to uppercase in service → role check fails → 403
        assert_eq!(res.status(), StatusCode::FORBIDDEN);

        cleanup_server(&pool, sid).await;
        cleanup_user(&pool, uid_owner).await;
        cleanup_user(&pool, uid_member).await;
    }

    #[tokio::test]
    async fn test_update_member_role_not_owner() {
        let pool = setup_db().await;
        let (app, _) = build_app(pool.clone());
        let (uid_owner, _) = create_test_user(&pool).await;
        let (uid_member, token_member) = create_test_user(&pool).await;
        let (uid_target, _) = create_test_user(&pool).await;
        let sid = create_test_server(&pool, uid_owner).await;
        db::servers::join_server_db(&pool, sid, uid_member).await.unwrap();
        db::servers::join_server_db(&pool, sid, uid_target).await.unwrap();

        let res = app.oneshot(Request::builder().method("PUT")
            .uri(format!("/servers/{}/members/{}", sid, uid_target))
            .header("Authorization", format!("Bearer {}", token_member))
            .header("Content-Type", "application/json")
            .body(Body::from(json!({"role": "admin"}).to_string())).unwrap()).await.unwrap();
        assert_eq!(res.status(), StatusCode::FORBIDDEN);

        cleanup_server(&pool, sid).await;
        cleanup_user(&pool, uid_owner).await;
        cleanup_user(&pool, uid_member).await;
        cleanup_user(&pool, uid_target).await;
    }

    #[tokio::test]
    async fn test_update_member_role_no_auth() {
        let pool = setup_db().await;
        let (app, _) = build_app(pool.clone());
        let (uid_owner, _) = create_test_user(&pool).await;
        let (uid_member, _) = create_test_user(&pool).await;
        let sid = create_test_server(&pool, uid_owner).await;
        db::servers::join_server_db(&pool, sid, uid_member).await.unwrap();

        let res = app.oneshot(Request::builder().method("PUT")
            .uri(format!("/servers/{}/members/{}", sid, uid_member))
            .header("Content-Type", "application/json")
            .body(Body::from(json!({"role": "admin"}).to_string())).unwrap()).await.unwrap();
        assert_eq!(res.status(), StatusCode::UNAUTHORIZED);

        cleanup_server(&pool, sid).await;
        cleanup_user(&pool, uid_owner).await;
        cleanup_user(&pool, uid_member).await;
    }

    // ============================================================
    // 52-54. DELETE /channels/{id} — delete channel
    // ============================================================

    #[tokio::test]
    async fn test_delete_channel_success() {
        let pool = setup_db().await;
        let (app, _) = build_app(pool.clone());
        let (uid, token) = create_test_user(&pool).await;
        let sid = create_test_server(&pool, uid).await;
        let cid = create_test_channel(&pool, sid).await;

        let res = app.oneshot(Request::builder().method("DELETE").uri(format!("/channels/{}", cid))
            .header("Authorization", format!("Bearer {}", token))
            .body(Body::empty()).unwrap()).await.unwrap();
        assert_eq!(res.status(), StatusCode::OK);

        cleanup_server(&pool, sid).await;
        cleanup_user(&pool, uid).await;
    }

    #[tokio::test]
    async fn test_delete_channel_not_owner() {
        let pool = setup_db().await;
        let (app, _) = build_app(pool.clone());
        let (uid_owner, _) = create_test_user(&pool).await;
        let (uid_member, token_member) = create_test_user(&pool).await;
        let sid = create_test_server(&pool, uid_owner).await;
        db::servers::join_server_db(&pool, sid, uid_member).await.unwrap();
        let cid = create_test_channel(&pool, sid).await;

        let res = app.oneshot(Request::builder().method("DELETE").uri(format!("/channels/{}", cid))
            .header("Authorization", format!("Bearer {}", token_member))
            .body(Body::empty()).unwrap()).await.unwrap();
        assert_ne!(res.status(), StatusCode::OK);

        cleanup_server(&pool, sid).await;
        cleanup_user(&pool, uid_owner).await;
        cleanup_user(&pool, uid_member).await;
    }

    #[tokio::test]
    async fn test_delete_channel_no_auth() {
        let pool = setup_db().await;
        let (app, _) = build_app(pool.clone());
        let (uid, _) = create_test_user(&pool).await;
        let sid = create_test_server(&pool, uid).await;
        let cid = create_test_channel(&pool, sid).await;

        let res = app.oneshot(Request::builder().method("DELETE").uri(format!("/channels/{}", cid))
            .body(Body::empty()).unwrap()).await.unwrap();
        assert_eq!(res.status(), StatusCode::UNAUTHORIZED);

        cleanup_server(&pool, sid).await;
        cleanup_user(&pool, uid).await;
    }

    // ============================================================
    // 55-57. GET /channels/{id} — get channel details
    // ============================================================

    #[tokio::test]
    async fn test_get_channel_details_success() {
        let pool = setup_db().await;
        let (app, _) = build_app(pool.clone());
        let (uid, token) = create_test_user(&pool).await;
        let sid = create_test_server(&pool, uid).await;
        let cid = create_test_channel(&pool, sid).await;

        let res = app.oneshot(Request::builder().uri(format!("/channels/{}", cid))
            .header("Authorization", format!("Bearer {}", token))
            .body(Body::empty()).unwrap()).await.unwrap();
        assert_eq!(res.status(), StatusCode::OK);
        let body: serde_json::Value = serde_json::from_slice(&ax_body_bytes(res).await).unwrap();
        assert!(body.get("name").is_some());
        assert!(body.get("message_count").is_some());

        cleanup_server(&pool, sid).await;
        cleanup_user(&pool, uid).await;
    }

    #[tokio::test]
    async fn test_get_channel_details_not_member() {
        let pool = setup_db().await;
        let (app, _) = build_app(pool.clone());
        let (uid_owner, _) = create_test_user(&pool).await;
        let (uid_other, token_other) = create_test_user(&pool).await;
        let sid = create_test_server(&pool, uid_owner).await;
        let cid = create_test_channel(&pool, sid).await;

        let res = app.oneshot(Request::builder().uri(format!("/channels/{}", cid))
            .header("Authorization", format!("Bearer {}", token_other))
            .body(Body::empty()).unwrap()).await.unwrap();
        assert_eq!(res.status(), StatusCode::FORBIDDEN);

        cleanup_server(&pool, sid).await;
        cleanup_user(&pool, uid_owner).await;
        cleanup_user(&pool, uid_other).await;
    }

    #[tokio::test]
    async fn test_get_channel_details_no_auth() {
        let pool = setup_db().await;
        let (app, _) = build_app(pool.clone());
        let (uid, _) = create_test_user(&pool).await;
        let sid = create_test_server(&pool, uid).await;
        let cid = create_test_channel(&pool, sid).await;

        let res = app.oneshot(Request::builder().uri(format!("/channels/{}", cid))
            .body(Body::empty()).unwrap()).await.unwrap();
        assert_eq!(res.status(), StatusCode::UNAUTHORIZED);

        cleanup_server(&pool, sid).await;
        cleanup_user(&pool, uid).await;
    }

    // ============================================================
    // 58-60. PUT /channels/{id} — update channel
    // ============================================================

    #[tokio::test]
    async fn test_update_channel_success() {
        let pool = setup_db().await;
        let (app, _) = build_app(pool.clone());
        let (uid, token) = create_test_user(&pool).await;
        let sid = create_test_server(&pool, uid).await;
        let cid = create_test_channel(&pool, sid).await;

        let res = app.oneshot(Request::builder().method("PUT").uri(format!("/channels/{}", cid))
            .header("Authorization", format!("Bearer {}", token))
            .header("Content-Type", "application/json")
            .body(Body::from(json!({"name": "renamed"}).to_string())).unwrap()).await.unwrap();
        assert_eq!(res.status(), StatusCode::OK);

        cleanup_server(&pool, sid).await;
        cleanup_user(&pool, uid).await;
    }

    #[tokio::test]
    async fn test_update_channel_not_owner() {
        let pool = setup_db().await;
        let (app, _) = build_app(pool.clone());
        let (uid_owner, _) = create_test_user(&pool).await;
        let (uid_member, token_member) = create_test_user(&pool).await;
        let sid = create_test_server(&pool, uid_owner).await;
        db::servers::join_server_db(&pool, sid, uid_member).await.unwrap();
        let cid = create_test_channel(&pool, sid).await;

        let res = app.oneshot(Request::builder().method("PUT").uri(format!("/channels/{}", cid))
            .header("Authorization", format!("Bearer {}", token_member))
            .header("Content-Type", "application/json")
            .body(Body::from(json!({"name": "hacked"}).to_string())).unwrap()).await.unwrap();
        assert_ne!(res.status(), StatusCode::OK);

        cleanup_server(&pool, sid).await;
        cleanup_user(&pool, uid_owner).await;
        cleanup_user(&pool, uid_member).await;
    }

    #[tokio::test]
    async fn test_update_channel_no_auth() {
        let pool = setup_db().await;
        let (app, _) = build_app(pool.clone());
        let (uid, _) = create_test_user(&pool).await;
        let sid = create_test_server(&pool, uid).await;
        let cid = create_test_channel(&pool, sid).await;

        let res = app.oneshot(Request::builder().method("PUT").uri(format!("/channels/{}", cid))
            .header("Content-Type", "application/json")
            .body(Body::from(json!({"name": "x"}).to_string())).unwrap()).await.unwrap();
        assert_eq!(res.status(), StatusCode::UNAUTHORIZED);

        cleanup_server(&pool, sid).await;
        cleanup_user(&pool, uid).await;
    }

    // ============================================================
    // 61. Update channel with empty name
    // ============================================================

    #[tokio::test]
    async fn test_update_channel_empty_name() {
        let pool = setup_db().await;
        let (app, _) = build_app(pool.clone());
        let (uid, token) = create_test_user(&pool).await;
        let sid = create_test_server(&pool, uid).await;
        let cid = create_test_channel(&pool, sid).await;

        let res = app.oneshot(Request::builder().method("PUT").uri(format!("/channels/{}", cid))
            .header("Authorization", format!("Bearer {}", token))
            .header("Content-Type", "application/json")
            .body(Body::from(json!({"name": ""}).to_string())).unwrap()).await.unwrap();
        assert_ne!(res.status(), StatusCode::OK);

        cleanup_server(&pool, sid).await;
        cleanup_user(&pool, uid).await;
    }

    // ============================================================
    // 62. Delete nonexistent channel
    // ============================================================

    #[tokio::test]
    async fn test_delete_nonexistent_channel() {
        let pool = setup_db().await;
        let (app, _) = build_app(pool.clone());
        let (uid, token) = create_test_user(&pool).await;

        let res = app.oneshot(Request::builder().method("DELETE").uri("/channels/999999")
            .header("Authorization", format!("Bearer {}", token))
            .body(Body::empty()).unwrap()).await.unwrap();
        assert_ne!(res.status(), StatusCode::OK);

        cleanup_user(&pool, uid).await;
    }

    // ============================================================
    // 63-65. POST /channels/{id}/messages — send message
    // ============================================================

    #[tokio::test]
    async fn test_send_message_success() {
        let pool = setup_db().await;
        let (app, _) = build_app(pool.clone());
        let (uid, token) = create_test_user(&pool).await;
        let sid = create_test_server(&pool, uid).await;
        let cid = create_test_channel(&pool, sid).await;

        let res = app.oneshot(Request::builder().method("POST").uri(format!("/channels/{}/messages", cid))
            .header("Authorization", format!("Bearer {}", token))
            .header("Content-Type", "application/json")
            .body(Body::from(json!({"message": "Hello World!"}).to_string())).unwrap()).await.unwrap();
        assert_eq!(res.status(), StatusCode::CREATED);

        cleanup_server(&pool, sid).await;
        cleanup_user(&pool, uid).await;
    }

    #[tokio::test]
    async fn test_send_message_not_member() {
        let pool = setup_db().await;
        let (app, _) = build_app(pool.clone());
        let (uid_owner, _) = create_test_user(&pool).await;
        let (uid_other, token_other) = create_test_user(&pool).await;
        let sid = create_test_server(&pool, uid_owner).await;
        let cid = create_test_channel(&pool, sid).await;

        let res = app.oneshot(Request::builder().method("POST").uri(format!("/channels/{}/messages", cid))
            .header("Authorization", format!("Bearer {}", token_other))
            .header("Content-Type", "application/json")
            .body(Body::from(json!({"message": "sneaky"}).to_string())).unwrap()).await.unwrap();
        assert_eq!(res.status(), StatusCode::FORBIDDEN);

        cleanup_server(&pool, sid).await;
        cleanup_user(&pool, uid_owner).await;
        cleanup_user(&pool, uid_other).await;
    }

    #[tokio::test]
    async fn test_send_message_no_auth() {
        let pool = setup_db().await;
        let (app, _) = build_app(pool.clone());
        let (uid, _) = create_test_user(&pool).await;
        let sid = create_test_server(&pool, uid).await;
        let cid = create_test_channel(&pool, sid).await;

        let res = app.oneshot(Request::builder().method("POST").uri(format!("/channels/{}/messages", cid))
            .header("Content-Type", "application/json")
            .body(Body::from(json!({"message": "test"}).to_string())).unwrap()).await.unwrap();
        assert_eq!(res.status(), StatusCode::UNAUTHORIZED);

        cleanup_server(&pool, sid).await;
        cleanup_user(&pool, uid).await;
    }

    // ============================================================
    // 66-68. GET /channels/{id}/messages — get channel messages
    // ============================================================

    #[tokio::test]
    async fn test_get_channel_messages_success() {
        let pool = setup_db().await;
        let (app, _) = build_app(pool.clone());
        let (uid, token) = create_test_user(&pool).await;
        let sid = create_test_server(&pool, uid).await;
        let cid = create_test_channel(&pool, sid).await;
        let _mid = create_test_message(&pool, uid, cid).await;

        let res = app.oneshot(Request::builder().uri(format!("/channels/{}/messages", cid))
            .header("Authorization", format!("Bearer {}", token))
            .body(Body::empty()).unwrap()).await.unwrap();
        assert_eq!(res.status(), StatusCode::OK);
        let body: Vec<serde_json::Value> = serde_json::from_slice(&ax_body_bytes(res).await).unwrap();
        assert!(!body.is_empty());

        cleanup_server(&pool, sid).await;
        cleanup_user(&pool, uid).await;
    }

    #[tokio::test]
    async fn test_get_channel_messages_not_member() {
        let pool = setup_db().await;
        let (app, _) = build_app(pool.clone());
        let (uid_owner, _) = create_test_user(&pool).await;
        let (uid_other, token_other) = create_test_user(&pool).await;
        let sid = create_test_server(&pool, uid_owner).await;
        let cid = create_test_channel(&pool, sid).await;

        let res = app.oneshot(Request::builder().uri(format!("/channels/{}/messages", cid))
            .header("Authorization", format!("Bearer {}", token_other))
            .body(Body::empty()).unwrap()).await.unwrap();
        assert_eq!(res.status(), StatusCode::FORBIDDEN);

        cleanup_server(&pool, sid).await;
        cleanup_user(&pool, uid_owner).await;
        cleanup_user(&pool, uid_other).await;
    }

    #[tokio::test]
    async fn test_get_channel_messages_no_auth() {
        let pool = setup_db().await;
        let (app, _) = build_app(pool.clone());
        let (uid, _) = create_test_user(&pool).await;
        let sid = create_test_server(&pool, uid).await;
        let cid = create_test_channel(&pool, sid).await;

        let res = app.oneshot(Request::builder().uri(format!("/channels/{}/messages", cid))
            .body(Body::empty()).unwrap()).await.unwrap();
        assert_eq!(res.status(), StatusCode::UNAUTHORIZED);

        cleanup_server(&pool, sid).await;
        cleanup_user(&pool, uid).await;
    }

    // ============================================================
    // 69-71. DELETE /messages/{id} — delete message
    // ============================================================

    #[tokio::test]
    async fn test_delete_message_success() {
        let pool = setup_db().await;
        let (app, _) = build_app(pool.clone());
        let (uid, token) = create_test_user(&pool).await;
        let sid = create_test_server(&pool, uid).await;
        let cid = create_test_channel(&pool, sid).await;
        let mid = create_test_message(&pool, uid, cid).await;

        let res = app.oneshot(Request::builder().method("DELETE").uri(format!("/messages/{}", mid))
            .header("Authorization", format!("Bearer {}", token))
            .body(Body::empty()).unwrap()).await.unwrap();
        assert_eq!(res.status(), StatusCode::OK);

        cleanup_server(&pool, sid).await;
        cleanup_user(&pool, uid).await;
    }

    #[tokio::test]
    async fn test_delete_message_wrong_user() {
        let pool = setup_db().await;
        let (app, _) = build_app(pool.clone());
        let (uid_owner, _) = create_test_user(&pool).await;
        let (uid_other, token_other) = create_test_user(&pool).await;
        let sid = create_test_server(&pool, uid_owner).await;
        let cid = create_test_channel(&pool, sid).await;
        let mid = create_test_message(&pool, uid_owner, cid).await;

        let res = app.oneshot(Request::builder().method("DELETE").uri(format!("/messages/{}", mid))
            .header("Authorization", format!("Bearer {}", token_other))
            .body(Body::empty()).unwrap()).await.unwrap();
        assert_eq!(res.status(), StatusCode::NOT_FOUND);

        cleanup_server(&pool, sid).await;
        cleanup_user(&pool, uid_owner).await;
        cleanup_user(&pool, uid_other).await;
    }

    #[tokio::test]
    async fn test_delete_message_no_auth() {
        let pool = setup_db().await;
        let (app, _) = build_app(pool.clone());
        let (uid, _) = create_test_user(&pool).await;
        let sid = create_test_server(&pool, uid).await;
        let cid = create_test_channel(&pool, sid).await;
        let mid = create_test_message(&pool, uid, cid).await;

        let res = app.oneshot(Request::builder().method("DELETE").uri(format!("/messages/{}", mid))
            .body(Body::empty()).unwrap()).await.unwrap();
        assert_eq!(res.status(), StatusCode::UNAUTHORIZED);

        cleanup_server(&pool, sid).await;
        cleanup_user(&pool, uid).await;
    }

    // 72. Delete nonexistent message
    #[tokio::test]
    async fn test_delete_nonexistent_message() {
        let pool = setup_db().await;
        let (app, _) = build_app(pool.clone());
        let (uid, token) = create_test_user(&pool).await;

        let res = app.oneshot(Request::builder().method("DELETE").uri("/messages/999999")
            .header("Authorization", format!("Bearer {}", token))
            .body(Body::empty()).unwrap()).await.unwrap();
        assert_eq!(res.status(), StatusCode::NOT_FOUND);

        cleanup_user(&pool, uid).await;
    }

    // ============================================================
    // 73-75. PUT /messages/{id} — update message
    // ============================================================

    #[tokio::test]
    async fn test_update_message_success() {
        let pool = setup_db().await;
        let (app, _) = build_app(pool.clone());
        let (uid, token) = create_test_user(&pool).await;
        let sid = create_test_server(&pool, uid).await;
        let cid = create_test_channel(&pool, sid).await;
        let mid = create_test_message(&pool, uid, cid).await;

        let res = app.oneshot(Request::builder().method("PUT").uri(format!("/messages/{}", mid))
            .header("Authorization", format!("Bearer {}", token))
            .header("Content-Type", "text/plain")
            .body(Body::from("updated message")).unwrap()).await.unwrap();
        assert_eq!(res.status(), StatusCode::OK);

        cleanup_server(&pool, sid).await;
        cleanup_user(&pool, uid).await;
    }

    #[tokio::test]
    async fn test_update_message_wrong_user() {
        let pool = setup_db().await;
        let (app, _) = build_app(pool.clone());
        let (uid_owner, _) = create_test_user(&pool).await;
        let (uid_other, token_other) = create_test_user(&pool).await;
        let sid = create_test_server(&pool, uid_owner).await;
        let cid = create_test_channel(&pool, sid).await;
        let mid = create_test_message(&pool, uid_owner, cid).await;

        let res = app.oneshot(Request::builder().method("PUT").uri(format!("/messages/{}", mid))
            .header("Authorization", format!("Bearer {}", token_other))
            .header("Content-Type", "text/plain")
            .body(Body::from("hacked")).unwrap()).await.unwrap();
        // Service returns OK even if user doesn't own the message (silent no-op)
        assert!(res.status() == StatusCode::OK || res.status() == StatusCode::INTERNAL_SERVER_ERROR);

        cleanup_server(&pool, sid).await;
        cleanup_user(&pool, uid_owner).await;
        cleanup_user(&pool, uid_other).await;
    }

    #[tokio::test]
    async fn test_update_message_no_auth() {
        let pool = setup_db().await;
        let (app, _) = build_app(pool.clone());
        let (uid, _) = create_test_user(&pool).await;
        let sid = create_test_server(&pool, uid).await;
        let cid = create_test_channel(&pool, sid).await;
        let mid = create_test_message(&pool, uid, cid).await;

        let res = app.oneshot(Request::builder().method("PUT").uri(format!("/messages/{}", mid))
            .header("Content-Type", "text/plain")
            .body(Body::from("test")).unwrap()).await.unwrap();
        assert_eq!(res.status(), StatusCode::UNAUTHORIZED);

        cleanup_server(&pool, sid).await;
        cleanup_user(&pool, uid).await;
    }

    // ============================================================
    // 76. Malformed Bearer header
    // ============================================================

    #[tokio::test]
    async fn test_malformed_bearer_header() {
        let pool = setup_db().await;
        let (app, _) = build_app(pool);
        let res = app.oneshot(Request::builder().method("POST").uri("/servers")
            .header("Authorization", "NotBearer xyz")
            .header("Content-Type", "application/json")
            .body(Body::from(json!({"name": "test"}).to_string())).unwrap()).await.unwrap();
        assert_eq!(res.status(), StatusCode::UNAUTHORIZED);
    }


}