use async_trait::async_trait;
use chrono::{DateTime, Utc};
use sqlx::PgPool;
use uuid::Uuid;

use crate::domain::entities::conversation::Conversation;
use crate::domain::error::AppError;
use crate::domain::ports::conversation_repo::ConversationRepo;

#[derive(Clone)]
pub struct PgConversationRepo {
    pool: PgPool,
}

impl PgConversationRepo {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

#[derive(sqlx::FromRow)]
struct ConversationRow {
    id: Uuid,
    user_id: Uuid,
    title: Option<String>,
    model: String,
    system_prompt: Option<String>,
    is_archived: bool,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
}

impl From<ConversationRow> for Conversation {
    fn from(row: ConversationRow) -> Self {
        Self {
            id: row.id,
            user_id: row.user_id,
            title: row.title,
            model: row.model,
            system_prompt: row.system_prompt,
            is_archived: row.is_archived,
            created_at: row.created_at,
            updated_at: row.updated_at,
        }
    }
}

#[async_trait]
impl ConversationRepo for PgConversationRepo {
    async fn user_owns(&self, conversation_id: Uuid, user_id: Uuid) -> Result<bool, AppError> {
        let exists = sqlx::query_scalar::<_, i32>(
            r#"
            SELECT 1
            FROM conversations
            WHERE id = $1 AND user_id = $2
            "#,
        )
        .bind(conversation_id)
        .bind(user_id)
        .fetch_optional(&self.pool)
        .await?;

        Ok(exists.is_some())
    }

    async fn list_by_user(
        &self,
        user_id: Uuid,
        cursor: Option<Uuid>,
        limit: i64,
    ) -> Result<Vec<Conversation>, AppError> {
        let before = if let Some(cursor_id) = cursor {
            let created_at = sqlx::query_scalar::<_, DateTime<Utc>>(
                r#"
                SELECT created_at
                FROM conversations
                WHERE id = $1 AND user_id = $2
                "#,
            )
            .bind(cursor_id)
            .bind(user_id)
            .fetch_optional(&self.pool)
            .await?;

            match created_at {
                Some(value) => Some(value),
                None => return Err(AppError::NotFound("Conversation not found".to_string())),
            }
        } else {
            None
        };

        let rows = if let Some(before) = before {
            sqlx::query_as::<_, ConversationRow>(
                r#"
                SELECT id, user_id, title, model, system_prompt, is_archived, created_at, updated_at
                FROM conversations
                WHERE user_id = $1 AND created_at < $2
                ORDER BY created_at DESC
                LIMIT $3
                "#,
            )
            .bind(user_id)
            .bind(before)
            .bind(limit)
            .fetch_all(&self.pool)
            .await?
        } else {
            sqlx::query_as::<_, ConversationRow>(
                r#"
                SELECT id, user_id, title, model, system_prompt, is_archived, created_at, updated_at
                FROM conversations
                WHERE user_id = $1
                ORDER BY created_at DESC
                LIMIT $2
                "#,
            )
            .bind(user_id)
            .bind(limit)
            .fetch_all(&self.pool)
            .await?
        };

        Ok(rows.into_iter().map(Conversation::from).collect())
    }

    async fn get_by_id(
        &self,
        user_id: Uuid,
        conversation_id: Uuid,
    ) -> Result<Option<Conversation>, AppError> {
        let row = sqlx::query_as::<_, ConversationRow>(
            r#"
            SELECT id, user_id, title, model, system_prompt, is_archived, created_at, updated_at
            FROM conversations
            WHERE id = $1 AND user_id = $2
            "#,
        )
        .bind(conversation_id)
        .bind(user_id)
        .fetch_optional(&self.pool)
        .await?;

        Ok(row.map(Conversation::from))
    }

    async fn create(
        &self,
        user_id: Uuid,
        title: Option<String>,
        model: String,
        system_prompt: Option<String>,
    ) -> Result<Conversation, AppError> {
        let row = sqlx::query_as::<_, ConversationRow>(
            r#"
            INSERT INTO conversations (user_id, title, model, system_prompt)
            VALUES ($1, $2, $3, $4)
            RETURNING id, user_id, title, model, system_prompt, is_archived, created_at, updated_at
            "#,
        )
        .bind(user_id)
        .bind(title)
        .bind(model)
        .bind(system_prompt)
        .fetch_one(&self.pool)
        .await?;

        Ok(row.into())
    }

    async fn update(
        &self,
        user_id: Uuid,
        conversation_id: Uuid,
        title: Option<String>,
        model: Option<String>,
        system_prompt: Option<String>,
        is_archived: Option<bool>,
    ) -> Result<Option<Conversation>, AppError> {
        let row = sqlx::query_as::<_, ConversationRow>(
            r#"
            UPDATE conversations
            SET title = COALESCE($3, title),
                model = COALESCE($4, model),
                system_prompt = COALESCE($5, system_prompt),
                is_archived = COALESCE($6, is_archived),
                updated_at = NOW()
            WHERE id = $1 AND user_id = $2
            RETURNING id, user_id, title, model, system_prompt, is_archived, created_at, updated_at
            "#,
        )
        .bind(conversation_id)
        .bind(user_id)
        .bind(title)
        .bind(model)
        .bind(system_prompt)
        .bind(is_archived)
        .fetch_optional(&self.pool)
        .await?;

        Ok(row.map(Conversation::from))
    }

    async fn delete(&self, user_id: Uuid, conversation_id: Uuid) -> Result<bool, AppError> {
        let result = sqlx::query(
            r#"
            DELETE FROM conversations
            WHERE id = $1 AND user_id = $2
            "#,
        )
        .bind(conversation_id)
        .bind(user_id)
        .execute(&self.pool)
        .await?;

        Ok(result.rows_affected() > 0)
    }
}
