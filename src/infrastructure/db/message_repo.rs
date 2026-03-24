use async_trait::async_trait;
use chrono::{DateTime, Utc};
use sqlx::PgPool;
use uuid::Uuid;

use crate::domain::entities::message::{Message, MessageRole};
use crate::domain::error::AppError;
use crate::domain::ports::message_repo::MessageRepo;

#[derive(Clone)]
pub struct PgMessageRepo {
    pool: PgPool,
}

impl PgMessageRepo {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

#[derive(sqlx::FromRow)]
struct MessageRow {
    id: Uuid,
    conversation_id: Uuid,
    role: String,
    content: String,
    created_at: DateTime<Utc>,
}

impl From<MessageRow> for Message {
    fn from(row: MessageRow) -> Self {
        Message {
            id: row.id,
            conversation_id: row.conversation_id,
            role: MessageRole::from_str(&row.role),
            content: row.content,
            created_at: row.created_at,
        }
    }
}

#[async_trait]
impl MessageRepo for PgMessageRepo {
    async fn create_user_message(
        &self,
        conversation_id: Uuid,
        content: String,
    ) -> Result<Message, AppError> {
        let row = sqlx::query_as::<_, MessageRow>(
            r#"
            INSERT INTO messages (conversation_id, role, content)
            VALUES ($1, $2, $3)
            RETURNING id, conversation_id, role, content, created_at
            "#,
        )
        .bind(conversation_id)
        .bind(MessageRole::User.as_str())
        .bind(content)
        .fetch_one(&self.pool)
        .await?;

        Ok(row.into())
    }

    async fn list_by_conversation(
        &self,
        conversation_id: Uuid,
        cursor: Option<Uuid>,
        limit: i64,
    ) -> Result<Vec<Message>, AppError> {
        let before = if let Some(cursor_id) = cursor {
            let created_at = sqlx::query_scalar::<_, DateTime<Utc>>(
                r#"
                SELECT created_at
                FROM messages
                WHERE id = $1 AND conversation_id = $2
                "#,
            )
            .bind(cursor_id)
            .bind(conversation_id)
            .fetch_optional(&self.pool)
            .await?;

            match created_at {
                Some(value) => Some(value),
                None => return Err(AppError::NotFound("Message not found".to_string())),
            }
        } else {
            None
        };

        let rows = if let Some(before) = before {
            sqlx::query_as::<_, MessageRow>(
                r#"
                SELECT id, conversation_id, role, content, created_at
                FROM messages
                WHERE conversation_id = $1 AND created_at < $2
                ORDER BY created_at DESC
                LIMIT $3
                "#,
            )
            .bind(conversation_id)
            .bind(before)
            .bind(limit)
            .fetch_all(&self.pool)
            .await?
        } else {
            sqlx::query_as::<_, MessageRow>(
                r#"
                SELECT id, conversation_id, role, content, created_at
                FROM messages
                WHERE conversation_id = $1
                ORDER BY created_at DESC
                LIMIT $2
                "#,
            )
            .bind(conversation_id)
            .bind(limit)
            .fetch_all(&self.pool)
            .await?
        };

        Ok(rows.into_iter().map(Message::from).collect())
    }
}
