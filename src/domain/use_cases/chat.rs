use std::sync::Arc;

use tracing::warn;
use uuid::Uuid;

use crate::domain::entities::message::Message;
use crate::domain::error::AppError;
use crate::domain::ports::{
    conversation_repo::ConversationRepo, message_cache::MessageCache, message_repo::MessageRepo,
};

#[derive(Clone)]
pub struct SendMessageUseCase {
    message_repo: Arc<dyn MessageRepo>,
    conversation_repo: Arc<dyn ConversationRepo>,
    cache: Arc<dyn MessageCache>,
}

impl SendMessageUseCase {
    pub fn new(
        message_repo: Arc<dyn MessageRepo>,
        conversation_repo: Arc<dyn ConversationRepo>,
        cache: Arc<dyn MessageCache>,
    ) -> Self {
        Self {
            message_repo,
            conversation_repo,
            cache,
        }
    }

    pub async fn execute(
        &self,
        conversation_id: Uuid,
        user_id: Uuid,
        content: String,
    ) -> Result<Message, AppError> {
        let owns = self
            .conversation_repo
            .user_owns(conversation_id, user_id)
            .await?;
        if !owns {
            return Err(AppError::NotFound("Conversation not found".to_string()));
        }

        let message = self
            .message_repo
            .create_user_message(conversation_id, content)
            .await?;

        if let Err(err) = self.cache.push_recent(conversation_id, &message).await {
            warn!(error = %err, conversation_id = %conversation_id, "failed to update redis cache");
        }

        Ok(message)
    }
    pub async fn list_messages(
        &self,
        conversation_id: Uuid,
        user_id: Uuid,
        cursor: Option<Uuid>,
        limit: i64,
    ) -> Result<Vec<Message>, AppError> {
        let owns = self
            .conversation_repo
            .user_owns(conversation_id, user_id)
            .await?;
        if !owns {
            return Err(AppError::NotFound("Conversation not found".to_string()));
        }

        self.message_repo
            .list_by_conversation(conversation_id, cursor, limit)
            .await
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use async_trait::async_trait;
    use chrono::Utc;

    use crate::domain::entities::conversation::Conversation;

    struct StubConversationRepo {
        owns: bool,
    }

    #[async_trait]
    impl ConversationRepo for StubConversationRepo {
        async fn user_owns(
            &self,
            _conversation_id: Uuid,
            _user_id: Uuid,
        ) -> Result<bool, AppError> {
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

        async fn delete(&self, _user_id: Uuid, _conversation_id: Uuid) -> Result<bool, AppError> {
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
            Ok(Message::user(
                Uuid::new_v4(),
                conversation_id,
                content,
                Utc::now(),
            ))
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

    struct StubCache {
        fail: bool,
    }

    #[async_trait]
    impl MessageCache for StubCache {
        async fn push_recent(
            &self,
            _conversation_id: Uuid,
            _message: &Message,
        ) -> Result<(), AppError> {
            if self.fail {
                Err(AppError::Internal(anyhow::anyhow!("cache error")))
            } else {
                Ok(())
            }
        }
    }

    #[tokio::test]
    async fn returns_not_found_when_user_does_not_own_conversation() {
        let use_case = SendMessageUseCase::new(
            Arc::new(StubMessageRepo),
            Arc::new(StubConversationRepo { owns: false }),
            Arc::new(StubCache { fail: false }),
        );

        let result = use_case
            .execute(Uuid::new_v4(), Uuid::new_v4(), "hello".to_string())
            .await;

        assert!(matches!(result, Err(AppError::NotFound(_))));
    }

    #[tokio::test]
    async fn succeeds_even_when_cache_fails() {
        let use_case = SendMessageUseCase::new(
            Arc::new(StubMessageRepo),
            Arc::new(StubConversationRepo { owns: true }),
            Arc::new(StubCache { fail: true }),
        );

        let result = use_case
            .execute(Uuid::new_v4(), Uuid::new_v4(), "hello".to_string())
            .await;

        assert!(result.is_ok());
    }
}
