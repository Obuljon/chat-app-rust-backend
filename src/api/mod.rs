pub mod dto;
pub mod handlers;
pub mod middleware;
pub mod routes;
pub mod ws;

use crate::domain::use_cases::auth::AuthUseCase;
use crate::domain::use_cases::chat::SendMessageUseCase;
use crate::domain::use_cases::conversations::ConversationUseCase;
use crate::domain::use_cases::friends::FriendUseCase;

#[derive(Clone)]
pub struct AppState {
    pub send_message: SendMessageUseCase,
    pub conversations: ConversationUseCase,
    pub friends: FriendUseCase,
    pub auth: AuthUseCase,
    pub jwt_secret: String,
    pub jwt_access_ttl_minutes: i64,
}
