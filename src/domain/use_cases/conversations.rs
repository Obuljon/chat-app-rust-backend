use std::sync::Arc;

use tracing::instrument;
use uuid::Uuid;

use crate::domain::entities::conversation::Conversation;
use crate::domain::error::AppError;
use crate::domain::ports::conversation_repo::ConversationRepo;

const DEFAULT_MODEL: &str = "claude-sonnet-4-20250514";

#[derive(Clone)]
pub struct ConversationUseCase {
    repo: Arc<dyn ConversationRepo>,
}

impl ConversationUseCase {
    pub fn new(repo: Arc<dyn ConversationRepo>) -> Self {
        Self { repo }
    }

    #[instrument(skip(self))]
    pub async fn list(
        &self,
        user_id: Uuid,
        cursor: Option<Uuid>,
        limit: i64,
    ) -> Result<Vec<Conversation>, AppError> {
        self.repo.list_by_user(user_id, cursor, limit).await
    }

    #[instrument(skip(self))]
    pub async fn create(
        &self,
        user_id: Uuid,
        title: Option<String>,
        model: Option<String>,
        system_prompt: Option<String>,
    ) -> Result<Conversation, AppError> {
        let model = model.unwrap_or_else(|| DEFAULT_MODEL.to_string());
        self.repo.create(user_id, title, model, system_prompt).await
    }

    #[instrument(skip(self))]
    pub async fn get(
        &self,
        user_id: Uuid,
        conversation_id: Uuid,
    ) -> Result<Conversation, AppError> {
        self.repo
            .get_by_id(user_id, conversation_id)
            .await?
            .ok_or_else(|| AppError::NotFound("Conversation not found".to_string()))
    }

    #[instrument(skip(self))]
    pub async fn update(
        &self,
        user_id: Uuid,
        conversation_id: Uuid,
        title: Option<String>,
        model: Option<String>,
        system_prompt: Option<String>,
        is_archived: Option<bool>,
    ) -> Result<Conversation, AppError> {
        self.repo
            .update(
                user_id,
                conversation_id,
                title,
                model,
                system_prompt,
                is_archived,
            )
            .await?
            .ok_or_else(|| AppError::NotFound("Conversation not found".to_string()))
    }

    #[instrument(skip(self))]
    pub async fn delete(&self, user_id: Uuid, conversation_id: Uuid) -> Result<(), AppError> {
        let deleted = self.repo.delete(user_id, conversation_id).await?;
        if deleted {
            Ok(())
        } else {
            Err(AppError::NotFound("Conversation not found".to_string()))
        }
    }
}
