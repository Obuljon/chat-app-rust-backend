use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use actix_web::{http::header, http::StatusCode, test, web, App};
use async_trait::async_trait;
use chrono::{Duration, Utc};
use jsonwebtoken::{encode, EncodingKey, Header};
use serde::Serialize;
use serde_json::{json, Value};
use uuid::Uuid;

use ai_chat_backend::api::routes;
use ai_chat_backend::api::AppState;
use ai_chat_backend::domain::entities::conversation::Conversation;
use ai_chat_backend::domain::entities::message::Message;
use ai_chat_backend::domain::entities::social::{
    FriendProfile, FriendRequestList, RelationshipStatus,
};
use ai_chat_backend::domain::entities::user::User;
use ai_chat_backend::domain::error::AppError;
use ai_chat_backend::domain::ports::{
    conversation_repo::ConversationRepo, friend_repo::FriendRepo, message_cache::MessageCache,
    message_repo::MessageRepo, user_repo::UserRepo,
};
use ai_chat_backend::domain::use_cases::auth::AuthUseCase;
use ai_chat_backend::domain::use_cases::chat::SendMessageUseCase;
use ai_chat_backend::domain::use_cases::conversations::ConversationUseCase;
use ai_chat_backend::domain::use_cases::friends::FriendUseCase;

#[derive(Default)]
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

#[derive(Default)]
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

#[derive(Default)]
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

struct StubUserRepo {
    users_by_id: HashMap<Uuid, User>,
    users_by_email: HashMap<String, User>,
}

impl StubUserRepo {
    fn new(users: Vec<User>) -> Self {
        let mut users_by_id = HashMap::new();
        let mut users_by_email = HashMap::new();

        for user in users {
            users_by_email.insert(user.email.clone(), user.clone());
            users_by_id.insert(user.id, user);
        }

        Self {
            users_by_id,
            users_by_email,
        }
    }
}

#[async_trait]
impl UserRepo for StubUserRepo {
    async fn find_by_id(&self, user_id: Uuid) -> Result<Option<User>, AppError> {
        Ok(self.users_by_id.get(&user_id).cloned())
    }

    async fn find_by_email(&self, email: &str) -> Result<Option<User>, AppError> {
        Ok(self.users_by_email.get(email).cloned())
    }

    async fn find_by_username(&self, username: &str) -> Result<Option<User>, AppError> {
        Ok(self
            .users_by_id
            .values()
            .find(|user| user.username == username)
            .cloned())
    }

    async fn create(
        &self,
        _username: &str,
        _email: &str,
        _password_hash: &str,
    ) -> Result<User, AppError> {
        Err(AppError::Internal(anyhow::anyhow!("not implemented")))
    }
}

struct RecordingFriendRepo {
    list_calls: Mutex<Vec<(Uuid, i64, i64)>>,
    request_calls: Mutex<Vec<(Uuid, Uuid)>>,
    friends: Vec<FriendProfile>,
}

impl RecordingFriendRepo {
    fn new(friends: Vec<FriendProfile>) -> Self {
        Self {
            list_calls: Mutex::new(Vec::new()),
            request_calls: Mutex::new(Vec::new()),
            friends,
        }
    }
}

#[async_trait]
impl FriendRepo for RecordingFriendRepo {
    async fn relationship_status(
        &self,
        _user_id: Uuid,
        _other_user_id: Uuid,
    ) -> Result<RelationshipStatus, AppError> {
        Ok(RelationshipStatus::None)
    }

    async fn create_request(&self, requester_id: Uuid, recipient_id: Uuid) -> Result<(), AppError> {
        self.request_calls
            .lock()
            .unwrap()
            .push((requester_id, recipient_id));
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
        user_id: Uuid,
        limit: i64,
        skip: i64,
    ) -> Result<Vec<FriendProfile>, AppError> {
        self.list_calls.lock().unwrap().push((user_id, limit, skip));
        Ok(self.friends.clone())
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
        Ok(true)
    }
}

#[derive(Serialize)]
struct Claims {
    sub: String,
    exp: usize,
}

fn build_user(id: Uuid, username: &str, email: &str) -> User {
    User {
        id,
        username: username.to_string(),
        email: email.to_string(),
        password_hash: "hashed".to_string(),
        is_active: true,
        created_at: Utc::now(),
        updated_at: Utc::now(),
    }
}

fn build_state(
    secret: &str,
    user_repo: Arc<dyn UserRepo>,
    friend_repo: Arc<dyn FriendRepo>,
) -> AppState {
    let conversation_repo: Arc<dyn ConversationRepo> = Arc::new(StubConversationRepo);
    let message_repo: Arc<dyn MessageRepo> = Arc::new(StubMessageRepo);
    let cache: Arc<dyn MessageCache> = Arc::new(StubCache);

    let auth = AuthUseCase::new(user_repo.clone());
    let conversations = ConversationUseCase::new(conversation_repo.clone());
    let friends = FriendUseCase::new(user_repo, friend_repo);
    let send_message = SendMessageUseCase::new(message_repo, conversation_repo, cache);

    AppState {
        send_message,
        conversations,
        friends,
        auth,
        jwt_secret: secret.to_string(),
        jwt_access_ttl_minutes: 15,
    }
}

fn build_jwt(secret: &str, user_id: Uuid) -> String {
    let claims = Claims {
        sub: user_id.to_string(),
        exp: (Utc::now() + Duration::minutes(5)).timestamp() as usize,
    };

    match encode(
        &Header::default(),
        &claims,
        &EncodingKey::from_secret(secret.as_bytes()),
    ) {
        Ok(token) => token,
        Err(err) => panic!("token encode failed: {err}"),
    }
}

#[actix_web::test]
async fn send_friend_request_uses_target_id_payload() {
    let secret = "secret";
    let current_user_id = Uuid::new_v4();
    let target_user_id = Uuid::new_v4();
    let target_user = build_user(target_user_id, "friend", "friend@example.com");
    let user_repo: Arc<dyn UserRepo> = Arc::new(StubUserRepo::new(vec![target_user.clone()]));
    let friend_repo = Arc::new(RecordingFriendRepo::new(vec![]));

    let state = build_state(secret, user_repo, friend_repo.clone());
    let app = test::init_service(
        App::new()
            .app_data(web::Data::new(state))
            .configure(routes::configure),
    )
    .await;

    let token = build_jwt(secret, current_user_id);
    let req = test::TestRequest::post()
        .uri("/api/v1/friends/requests")
        .insert_header((header::AUTHORIZATION, format!("Bearer {token}")))
        .set_json(json!({ "id": target_user_id }))
        .to_request();

    let resp = test::call_service(&app, req).await;
    assert_eq!(resp.status(), StatusCode::CREATED);

    let body: Value = test::read_body_json(resp).await;
    assert_eq!(body["success"], true);
    assert_eq!(body["data"]["id"], target_user_id.to_string());
    assert_eq!(body["data"]["status"], "outgoing_request");

    let calls = friend_repo.request_calls.lock().unwrap();
    assert_eq!(calls.as_slice(), &[(current_user_id, target_user_id)]);
}

#[actix_web::test]
async fn list_friends_passes_limit_and_skip() {
    let secret = "secret";
    let current_user_id = Uuid::new_v4();
    let friend_user = build_user(Uuid::new_v4(), "friend", "friend@example.com");
    let user_repo: Arc<dyn UserRepo> = Arc::new(StubUserRepo::new(vec![friend_user.clone()]));
    let friend_repo = Arc::new(RecordingFriendRepo::new(vec![FriendProfile {
        id: friend_user.id,
        username: friend_user.username.clone(),
        email: friend_user.email.clone(),
        joined_at: Utc::now(),
    }]));

    let state = build_state(secret, user_repo, friend_repo.clone());
    let app = test::init_service(
        App::new()
            .app_data(web::Data::new(state))
            .configure(routes::configure),
    )
    .await;

    let token = build_jwt(secret, current_user_id);
    let req = test::TestRequest::get()
        .uri("/api/v1/friends?limit=5&skip=10")
        .insert_header((header::AUTHORIZATION, format!("Bearer {token}")))
        .to_request();

    let resp = test::call_service(&app, req).await;
    assert_eq!(resp.status(), StatusCode::OK);

    let body: Value = test::read_body_json(resp).await;
    assert_eq!(body["success"], true);
    assert_eq!(body["data"]["items"].as_array().map(Vec::len), Some(1));

    let calls = friend_repo.list_calls.lock().unwrap();
    assert_eq!(calls.as_slice(), &[(current_user_id, 5, 10)]);
}
