use async_trait::async_trait;
use uuid::Uuid;

use crate::domain::entities::message::Message;
use crate::domain::error::AppError;

#[async_trait]
pub trait MessageRepo: Send + Sync {
    async fn create_user_message(
        &self,
        conversation_id: Uuid,
        content: String,
    ) -> Result<Message, AppError>;

    async fn list_by_conversation(
        &self,
        conversation_id: Uuid,
        cursor: Option<Uuid>,
        limit: i64,
    ) -> Result<Vec<Message>, AppError>;
}
