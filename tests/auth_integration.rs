use actix_web::{http::StatusCode, test, web, App};
use ai_chat_backend::{
    api::{routes, AppState},
    domain::{
        entities::{
            conversation::Conversation,
            message::Message,
            social::{FriendProfile, FriendRequestList, RelationshipStatus},
            user::User,
        },
        error::AppError,
        ports::{
            conversation_repo::ConversationRepo, friend_repo::FriendRepo,
            message_cache::MessageCache, message_repo::MessageRepo, user_repo::UserRepo,
        },
        use_cases::{
            auth::AuthUseCase, chat::SendMessageUseCase, conversations::ConversationUseCase,
            friends::FriendUseCase,
        },
    },
};
use argon2::{
    password_hash::{PasswordHasher, SaltString},
    Argon2,
};
use async_trait::async_trait;
use chrono::Utc;
use rand_core::OsRng;
use serde_json::{json, Value};
use std::{
    collections::HashMap,
    sync::{Arc, Mutex},
};
use uuid::Uuid;

struct StubUserRepo {
    users: Arc<Mutex<HashMap<String, User>>>,
}

impl StubUserRepo {
    fn new() -> Self {
        let existing_user = build_user("existinguser", "exists@example.com", "password123");
        let mut users = HashMap::new();
        users.insert(existing_user.email.clone(), existing_user);

        Self {
            users: Arc::new(Mutex::new(users)),
        }
    }
}

#[async_trait]
impl UserRepo for StubUserRepo {
    async fn find_by_id(&self, user_id: Uuid) -> Result<Option<User>, AppError> {
        let users = self.users.lock().unwrap();
        Ok(users.values().find(|user| user.id == user_id).cloned())
    }

    async fn find_by_email(&self, email: &str) -> Result<Option<User>, AppError> {
        let users = self.users.lock().unwrap();
        Ok(users.get(email).cloned())
    }

    async fn find_by_username(&self, username: &str) -> Result<Option<User>, AppError> {
        let users = self.users.lock().unwrap();
        Ok(users
            .values()
            .find(|user| user.username == username)
            .cloned())
    }

    async fn create(
        &self,
        username: &str,
        email: &str,
        password_hash: &str,
    ) -> Result<User, AppError> {
        let user = User {
            id: Uuid::new_v4(),
            username: username.to_string(),
            email: email.to_string(),
            password_hash: password_hash.to_string(),
            is_active: true,
            created_at: Utc::now(),
            updated_at: Utc::now(),
        };

        let mut users = self.users.lock().unwrap();
        users.insert(user.email.clone(), user.clone());

        Ok(user)
    }
}

struct StubConversationRepo;

#[async_trait]
impl ConversationRepo for StubConversationRepo {
    async fn user_owns(&self, _conversation_id: Uuid, _user_id: Uuid) -> Result<bool, AppError> {
        Ok(true)
    }

    async fn list_by_user(
        &self,
        _user_id: Uuid,
        _cursor: Option<Uuid>,
        _limit: i64,
    ) -> Result<Vec<Conversation>, AppError> {
        Ok(vec![])
    }

    async fn get_by_id(
        &self,
        _user_id: Uuid,
        _conversation_id: Uuid,
    ) -> Result<Option<Conversation>, AppError> {
        Ok(None)
    }

    async fn create(
        &self,
        _user_id: Uuid,
        _title: Option<String>,
        _model: String,
        _system_prompt: Option<String>,
    ) -> Result<Conversation, AppError> {
        Err(AppError::Internal(anyhow::anyhow!("not implemented")))
    }

    async fn update(
        &self,
        _user_id: Uuid,
        _conversation_id: Uuid,
        _title: Option<String>,
        _model: Option<String>,
        _system_prompt: Option<String>,
        _is_archived: Option<bool>,
    ) -> Result<Option<Conversation>, AppError> {
        Ok(None)
    }

    async fn delete(&self, _user_id: Uuid, _conversation_id: Uuid) -> Result<bool, AppError> {
        Ok(false)
    }
}

struct StubMessageRepo;

#[async_trait]
impl MessageRepo for StubMessageRepo {
    async fn create_user_message(
        &self,
        _conv_id: Uuid,
        _content: String,
    ) -> Result<Message, AppError> {
        Err(AppError::Internal(anyhow::anyhow!("not implemented")))
    }

    async fn list_by_conversation(
        &self,
        _conversation_id: Uuid,
        _cursor: Option<Uuid>,
        _limit: i64,
    ) -> Result<Vec<Message>, AppError> {
        Ok(vec![])
    }
}

struct StubCache;

#[async_trait]
impl MessageCache for StubCache {
    async fn push_recent(
        &self,
        _conversation_id: Uuid,
        _message: &Message,
    ) -> Result<(), AppError> {
        Ok(())
    }
}

struct StubFriendRepo;

#[async_trait]
impl FriendRepo for StubFriendRepo {
    async fn relationship_status(
        &self,
        _user_id: Uuid,
        _other_user_id: Uuid,
    ) -> Result<RelationshipStatus, AppError> {
        Ok(RelationshipStatus::None)
    }

    async fn create_request(
        &self,
        _requester_id: Uuid,
        _recipient_id: Uuid,
    ) -> Result<(), AppError> {
        Ok(())
    }

    async fn accept_request(
        &self,
        _requester_id: Uuid,
        _recipient_id: Uuid,
    ) -> Result<Option<FriendProfile>, AppError> {
        Ok(None)
    }

    async fn list_friends(
        &self,
        _user_id: Uuid,
        _limit: i64,
        _skip: i64,
    ) -> Result<Vec<FriendProfile>, AppError> {
        Ok(vec![])
    }

    async fn list_requests(&self, _user_id: Uuid) -> Result<FriendRequestList, AppError> {
        Ok(FriendRequestList {
            incoming: vec![],
            outgoing: vec![],
        })
    }

    async fn block_user(&self, _blocker_id: Uuid, _blocked_id: Uuid) -> Result<(), AppError> {
        Ok(())
    }

    async fn delete_friendship(&self, _user_id: Uuid, _friend_id: Uuid) -> Result<bool, AppError> {
        Ok(false)
    }
}

fn hash_password(password: &str) -> String {
    let salt = SaltString::generate(&mut OsRng);
    Argon2::default()
        .hash_password(password.as_bytes(), &salt)
        .unwrap()
        .to_string()
}

fn build_user(username: &str, email: &str, password: &str) -> User {
    User {
        id: Uuid::new_v4(),
        username: username.to_string(),
        email: email.to_string(),
        password_hash: hash_password(password),
        is_active: true,
        created_at: Utc::now(),
        updated_at: Utc::now(),
    }
}

fn build_state() -> AppState {
    let user_repo: Arc<dyn UserRepo> = Arc::new(StubUserRepo::new());
    let conversation_repo: Arc<dyn ConversationRepo> = Arc::new(StubConversationRepo);
    let message_repo: Arc<dyn MessageRepo> = Arc::new(StubMessageRepo);
    let cache: Arc<dyn MessageCache> = Arc::new(StubCache);
    let friend_repo: Arc<dyn FriendRepo> = Arc::new(StubFriendRepo);

    let auth = AuthUseCase::new(user_repo.clone());
    let conversations = ConversationUseCase::new(conversation_repo.clone());
    let friends = FriendUseCase::new(user_repo, friend_repo);
    let send_message = SendMessageUseCase::new(message_repo, conversation_repo, cache);

    AppState {
        send_message,
        conversations,
        friends,
        auth,
        jwt_secret: "secret".to_string(),
        jwt_access_ttl_minutes: 15,
    }
}

#[actix_web::test]
async fn register_user_succeeds() {
    let state = build_state();
    let app = test::init_service(
        App::new()
            .app_data(web::Data::new(state))
            .configure(routes::configure),
    )
    .await;

    let req = test::TestRequest::post()
        .uri("/api/v1/auth/register")
        .set_json(json!({
            "username": "testuser",
            "email": "test@example.com",
            "password": "password123"
        }))
        .to_request();

    let resp = test::call_service(&app, req).await;
    assert_eq!(resp.status(), StatusCode::CREATED);

    let body: Value = test::read_body_json(resp).await;
    assert_eq!(body["success"], true);
}

#[actix_web::test]
async fn register_user_fails_if_exists() {
    let state = build_state();
    let app = test::init_service(
        App::new()
            .app_data(web::Data::new(state))
            .configure(routes::configure),
    )
    .await;

    let req = test::TestRequest::post()
        .uri("/api/v1/auth/register")
        .set_json(json!({
            "username": "newuser",
            "email": "exists@example.com",
            "password": "password123"
        }))
        .to_request();

    let resp = test::call_service(&app, req).await;
    assert_eq!(resp.status(), StatusCode::CONFLICT);

    let body: Value = test::read_body_json(resp).await;
    assert_eq!(body["statusCode"], 409);
    assert_eq!(body["error"], "Conflict");
    assert_eq!(body["message"], "Conflict: Email already in use");
}

#[actix_web::test]
async fn login_succeeds() {
    let state = build_state();
    let app = test::init_service(
        App::new()
            .app_data(web::Data::new(state))
            .configure(routes::configure),
    )
    .await;

    let req = test::TestRequest::post()
        .uri("/api/v1/auth/login")
        .set_json(json!({
            "email": "exists@example.com",
            "password": "password123"
        }))
        .to_request();

    let resp = test::call_service(&app, req).await;
    assert_eq!(resp.status(), StatusCode::OK);

    let body: Value = test::read_body_json(resp).await;
    assert_eq!(body["success"], true);
    assert!(body["data"]["access_token"].as_str().is_some());
}

#[actix_web::test]
async fn login_fails_with_wrong_password() {
    let state = build_state();
    let app = test::init_service(
        App::new()
            .app_data(web::Data::new(state))
            .configure(routes::configure),
    )
    .await;

    let req = test::TestRequest::post()
        .uri("/api/v1/auth/login")
        .set_json(json!({
            "email": "exists@example.com",
            "password": "wrongpassword"
        }))
        .to_request();

    let resp = test::call_service(&app, req).await;
    assert_eq!(resp.status(), StatusCode::UNAUTHORIZED);

    let body: Value = test::read_body_json(resp).await;
    assert_eq!(body["statusCode"], 401);
    assert_eq!(body["error"], "Unauthorized");
    assert_eq!(body["message"], "Unauthorized: Invalid credentials");
}

#[actix_web::test]
async fn login_fails_with_unknown_user() {
    let state = build_state();
    let app = test::init_service(
        App::new()
            .app_data(web::Data::new(state))
            .configure(routes::configure),
    )
    .await;

    let req = test::TestRequest::post()
        .uri("/api/v1/auth/login")
        .set_json(json!({
            "email": "unknown@example.com",
            "password": "password123"
        }))
        .to_request();

    let resp = test::call_service(&app, req).await;
    assert_eq!(resp.status(), StatusCode::UNAUTHORIZED);

    let body: Value = test::read_body_json(resp).await;
    assert_eq!(body["statusCode"], 401);
    assert_eq!(body["error"], "Unauthorized");
    assert_eq!(body["message"], "Unauthorized: Invalid credentials");
}

#[actix_web::test]
async fn register_validation_errors_return_json_payload() {
    let state = build_state();
    let app = test::init_service(
        App::new()
            .app_data(web::Data::new(state))
            .configure(routes::configure),
    )
    .await;

    let req = test::TestRequest::post()
        .uri("/api/v1/auth/register")
        .set_json(json!({
            "username": "ab",
            "email": "bad-email",
            "password": "short"
        }))
        .to_request();

    let resp = test::call_service(&app, req).await;
    assert_eq!(resp.status(), StatusCode::BAD_REQUEST);

    let body: Value = test::read_body_json(resp).await;
    assert_eq!(body["statusCode"], 400);
    assert_eq!(body["error"], "Bad Request");

    let message = body["message"].as_str().unwrap();
    assert!(message.contains("username kamida 3 ta belgidan iborat bo'lishi kerak"));
    assert!(message.contains("email noto'g'ri formatda bo'lishi kerak"));
    assert!(message.contains("password kamida 8 ta belgidan iborat bo'lishi kerak"));
}

#[actix_web::test]
async fn login_validation_errors_return_json_payload() {
    let state = build_state();
    let app = test::init_service(
        App::new()
            .app_data(web::Data::new(state))
            .configure(routes::configure),
    )
    .await;

    let req = test::TestRequest::post()
        .uri("/api/v1/auth/login")
        .set_json(json!({
            "email": "bad-email",
            "password": "short"
        }))
        .to_request();

    let resp = test::call_service(&app, req).await;
    assert_eq!(resp.status(), StatusCode::BAD_REQUEST);

    let body: Value = test::read_body_json(resp).await;
    assert_eq!(body["statusCode"], 400);
    assert_eq!(body["error"], "Bad Request");

    let message = body["message"].as_str().unwrap();
    assert!(message.contains("email noto'g'ri formatda bo'lishi kerak"));
    assert!(message.contains("password kamida 8 ta belgidan iborat bo'lishi kerak"));
}

#[actix_web::test]
async fn register_missing_password_returns_validation_message() {
    let state = build_state();
    let app = test::init_service(
        App::new()
            .app_data(web::Data::new(state))
            .configure(routes::configure),
    )
    .await;

    let req = test::TestRequest::post()
        .uri("/api/v1/auth/register")
        .insert_header(("content-type", "application/json"))
        .set_payload(r#"{"username":"testuser","email":"test@example.com"}"#)
        .to_request();

    let resp = test::call_service(&app, req).await;
    assert_eq!(resp.status(), StatusCode::BAD_REQUEST);

    let body: Value = test::read_body_json(resp).await;
    assert_eq!(body["statusCode"], 400);
    assert_eq!(body["error"], "Bad Request");
    assert_eq!(body["message"], "password bo'lishi shart");
}

#[actix_web::test]
async fn register_missing_username_returns_validation_message() {
    let state = build_state();
    let app = test::init_service(
        App::new()
            .app_data(web::Data::new(state))
            .configure(routes::configure),
    )
    .await;

    let req = test::TestRequest::post()
        .uri("/api/v1/auth/register")
        .set_json(json!({
            "email": "test@example.com",
            "password": "password123"
        }))
        .to_request();

    let resp = test::call_service(&app, req).await;
    assert_eq!(resp.status(), StatusCode::BAD_REQUEST);

    let body: Value = test::read_body_json(resp).await;
    assert_eq!(body["statusCode"], 400);
    assert_eq!(body["error"], "Bad Request");
    assert_eq!(body["message"], "username bo'lishi shart");
}

#[actix_web::test]
async fn register_malformed_json_syntax_returns_json_payload() {
    let state = build_state();
    let app = test::init_service(
        App::new()
            .app_data(web::Data::new(state))
            .configure(routes::configure),
    )
    .await;

    let req = test::TestRequest::post()
        .uri("/api/v1/auth/register")
        .insert_header(("content-type", "application/json"))
        .set_payload(r#"{"username":"testuser","email":"test@example.com","password":"abc""#)
        .to_request();

    let resp = test::call_service(&app, req).await;
    assert_eq!(resp.status(), StatusCode::BAD_REQUEST);

    let body: Value = test::read_body_json(resp).await;
    assert_eq!(body["statusCode"], 400);
    assert_eq!(body["error"], "Bad Request");

    let message = body["message"].as_str().unwrap();
    assert!(message.contains("Json deserialize error"));
}
