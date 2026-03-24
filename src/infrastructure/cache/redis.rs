use async_trait::async_trait;
use deadpool_redis::{redis::AsyncCommands, Config as RedisConfig, Pool, Runtime};
use uuid::Uuid;

use crate::config::RedisSettings;
use crate::domain::entities::message::Message;
use crate::domain::error::AppError;
use crate::domain::ports::message_cache::MessageCache;

#[derive(Clone)]
pub struct RedisMessageCache {
    pool: Pool,
}

impl RedisMessageCache {
    pub fn new(pool: Pool) -> Self {
        Self { pool }
    }

    pub fn create_pool(settings: &RedisSettings) -> Result<Pool, deadpool_redis::CreatePoolError> {
        let cfg = RedisConfig::from_url(settings.url.clone());
        cfg.create_pool(Some(Runtime::Tokio1))
    }
}

#[async_trait]
impl MessageCache for RedisMessageCache {
    async fn push_recent(&self, conversation_id: Uuid, message: &Message) -> Result<(), AppError> {
        let key = format!("conv:{conversation_id}:messages");
        let payload = serde_json::to_string(message)
            .map_err(|err| AppError::Internal(anyhow::anyhow!(err)))?;

        let mut conn = self
            .pool
            .get()
            .await
            .map_err(|err| AppError::Internal(anyhow::anyhow!(err)))?;

        let _: () = conn
            .rpush(&key, payload)
            .await
            .map_err(|err| AppError::Internal(anyhow::anyhow!(err)))?;

        let _: () = conn
            .ltrim(&key, -50, -1)
            .await
            .map_err(|err| AppError::Internal(anyhow::anyhow!(err)))?;

        Ok(())
    }
}
