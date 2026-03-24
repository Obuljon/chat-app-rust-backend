use async_trait::async_trait;
use uuid::Uuid;

use crate::domain::entities::conversation::Conversation;
use crate::domain::error::AppError;

#[async_trait]
pub trait ConversationRepo: Send + Sync {
    async fn user_owns(&self, conversation_id: Uuid, user_id: Uuid) -> Result<bool, AppError>;

    async fn list_by_user(
        &self,
        user_id: Uuid,
        cursor: Option<Uuid>,
        limit: i64,
    ) -> Result<Vec<Conversation>, AppError>;

    async fn get_by_id(
        &self,
        user_id: Uuid,
        conversation_id: Uuid,
    ) -> Result<Option<Conversation>, AppError>;

    async fn create(
        &self,
        user_id: Uuid,
        title: Option<String>,
        model: String,
        system_prompt: Option<String>,
    ) -> Result<Conversation, AppError>;

    async fn update(
        &self,
        user_id: Uuid,
        conversation_id: Uuid,
        title: Option<String>,
        model: Option<String>,
        system_prompt: Option<String>,
        is_archived: Option<bool>,
    ) -> Result<Option<Conversation>, AppError>;

    async fn delete(&self, user_id: Uuid, conversation_id: Uuid) -> Result<bool, AppError>;
}
