use async_trait::async_trait;
use uuid::Uuid;

use crate::domain::entities::message::Message;
use crate::domain::error::AppError;

#[async_trait]
pub trait MessageCache: Send + Sync {
    async fn push_recent(&self, conversation_id: Uuid, message: &Message) -> Result<(), AppError>;
}
