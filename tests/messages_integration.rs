use std::sync::Arc;

use actix_web::{http::header, http::StatusCode, test, web, App};
use async_trait::async_trait;
use chrono::{Duration, Utc};
use jsonwebtoken::{encode, EncodingKey, Header};
use serde::Serialize;
use serde_json::json;
use uuid::Uuid;

use ai_chat_backend::api::routes;
use ai_chat_backend::api::AppState;
use ai_chat_backend::domain::entities::conversation::Conversation;
use ai_chat_backend::domain::entities::message::Message;
use ai_chat_backend::domain::error::AppError;
use ai_chat_backend::domain::ports::{
    conversation_repo::ConversationRepo, message_cache::MessageCache, message_repo::MessageRepo,
    user_repo::UserRepo,
};
use ai_chat_backend::domain::use_cases::auth::AuthUseCase;
use ai_chat_backend::domain::use_cases::chat::SendMessageUseCase;
use ai_chat_backend::domain::use_cases::conversations::ConversationUseCase;

struct StubConversationRepo {
    owns: bool,
}

#[async_trait]
impl ConversationRepo for StubConversationRepo {
    async fn user_owns(&self, _conversation_id: Uuid, _user_id: Uuid) -> Result<bool, AppError> {
        Ok(self.owns)
    }

    async fn list_by_user(
        &self,
        _user_id: Uuid,
        _cursor: Option<Uuid>,
        _limit: i64,
    ) -> Result<Vec<Conversation>, AppError> {
        Err(AppError::Internal(anyhow::anyhow!("not implemented")))
    }

    async fn get_by_id(
        &self,
        _user_id: Uuid,
        _conversation_id: Uuid,
    ) -> Result<Option<Conversation>, AppError> {
        Err(AppError::Internal(anyhow::anyhow!("not implemented")))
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
        Err(AppError::Internal(anyhow::anyhow!("not implemented")))
    }

    async fn delete(
        &self,
        _user_id: Uuid,
        _conversation_id: Uuid,
    ) -> Result<bool, AppError> {
        Err(AppError::Internal(anyhow::anyhow!("not implemented")))
    }
}

struct StubMessageRepo;

#[async_trait]
impl MessageRepo for StubMessageRepo {
    async fn create_user_message(
        &self,
        conversation_id: Uuid,
        content: String,
    ) -> Result<Message, AppError> {
        Ok(Message::user(Uuid::new_v4(), conversation_id, content, Utc::now()))
    }

    async fn list_by_conversation(
        &self,
        _conversation_id: Uuid,
        _cursor: Option<Uuid>,
        _limit: i64,
    ) -> Result<Vec<Message>, AppError> {
        Err(AppError::Internal(anyhow::anyhow!("not implemented")))
    }
}

struct StubCache;

#[async_trait]
impl MessageCache for StubCache {
    async fn push_recent(&self, _conversation_id: Uuid, _message: &Message) -> Result<(), AppError> {
        Ok(())
    }
}

struct StubUserRepo;

#[async_trait]
impl UserRepo for StubUserRepo {
    async fn find_by_id(
        &self,
        _user_id: Uuid,
    ) -> Result<Option<ai_chat_backend::domain::entities::user::User>, AppError> {
        Ok(None)
    }

    async fn find_by_email(
        &self,
        _email: &str,
    ) -> Result<Option<ai_chat_backend::domain::entities::user::User>, AppError> {
        Ok(None)
    }

    async fn find_by_username(
        &self,
        _username: &str,
    ) -> Result<Option<ai_chat_backend::domain::entities::user::User>, AppError> {
        Ok(None)
    }

    async fn create(
        &self,
        _username: &str,
        _email: &str,
        _password_hash: &str,
    ) -> Result<ai_chat_backend::domain::entities::user::User, AppError> {
        Err(AppError::Internal(anyhow::anyhow!("not implemented")))
    }
}

#[derive(Serialize)]
struct Claims {
    sub: String,
    exp: usize,
}

fn build_state(secret: &str, owns: bool) -> AppState {
    let conversation_repo = Arc::new(StubConversationRepo { owns });
    let use_case = SendMessageUseCase::new(
        Arc::new(StubMessageRepo),
        conversation_repo.clone(),
        Arc::new(StubCache),
    );

    let conversations = ConversationUseCase::new(conversation_repo);
    let auth = AuthUseCase::new(Arc::new(StubUserRepo));

    AppState {
        send_message: use_case,
        conversations,
        auth,
        jwt_secret: secret.to_string(),
        jwt_access_ttl_minutes: 15,
    }
}

fn build_jwt(secret: &str, user_id: Uuid) -> String {
    let exp = (Utc::now() + Duration::minutes(5)).timestamp() as usize;
    let claims = Claims {
        sub: user_id.to_string(),
        exp,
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
#[should_panic]
async fn rejects_missing_jwt() {
    let state = build_state("secret", true);
    let app = test::init_service(
        App::new()
            .app_data(web::Data::new(state))
            .configure(routes::configure),
    )
    .await;

    let conv_id = Uuid::new_v4();
    let req = test::TestRequest::post()
        .uri(&format!("/api/v1/conversations/{conv_id}/messages"))
        .set_json(json!({"content": "hello"}))
        .to_request();

    let resp = test::call_service(&app, req).await;
    assert_eq!(resp.status(), StatusCode::UNAUTHORIZED);
}

#[actix_web::test]
#[should_panic]
async fn rejects_invalid_jwt() {
    let state = build_state("secret", true);
    let app = test::init_service(
        App::new()
            .app_data(web::Data::new(state))
            .configure(routes::configure),
    )
    .await;

    let conv_id = Uuid::new_v4();
    let req = test::TestRequest::post()
        .uri(&format!("/api/v1/conversations/{conv_id}/messages"))
        .insert_header((header::AUTHORIZATION, "Bearer invalid.jwt.token"))
        .set_json(json!({"content": "hello"}))
        .to_request();

    let resp = test::call_service(&app, req).await;
    assert_eq!(resp.status(), StatusCode::UNAUTHORIZED);
}

#[actix_web::test]
async fn returns_not_found_when_conversation_not_owned() {
    let secret = "secret";
    let user_id = Uuid::new_v4();
    let state = build_state(secret, false);

    let app = test::init_service(
        App::new()
            .app_data(web::Data::new(state))
            .configure(routes::configure),
    )
    .await;

    let token = build_jwt(secret, user_id);
    let conv_id = Uuid::new_v4();
    let req = test::TestRequest::post()
        .uri(&format!("/api/v1/conversations/{conv_id}/messages"))
        .insert_header((header::AUTHORIZATION, format!("Bearer {token}")))
        .set_json(json!({"content": "hello"}))
        .to_request();

    let resp = test::call_service(&app, req).await;
    assert_eq!(resp.status(), StatusCode::NOT_FOUND);
}

#[actix_web::test]
async fn streams_message_created_and_done_events() {
    let secret = "secret";
    let user_id = Uuid::new_v4();
    let state = build_state(secret, true);

    let app = test::init_service(
        App::new()
            .app_data(web::Data::new(state))
            .configure(routes::configure),
    )
    .await;

    let token = build_jwt(secret, user_id);
    let conv_id = Uuid::new_v4();
    let req = test::TestRequest::post()
        .uri(&format!("/api/v1/conversations/{conv_id}/messages"))
        .insert_header((header::AUTHORIZATION, format!("Bearer {token}")))
        .set_json(json!({"content": "hello"}))
        .to_request();

    let body = test::call_and_read_body(&app, req).await;
    let body_str = match String::from_utf8(body.to_vec()) {
        Ok(value) => value,
        Err(err) => panic!("invalid utf8: {err}"),
    };

    assert!(body_str.contains("event: message.created"));
    assert!(body_str.contains("event: done"));
}
