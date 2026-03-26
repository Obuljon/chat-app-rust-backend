use async_trait::async_trait;
use chrono::{DateTime, Utc};
use sqlx::{PgPool, Postgres, Transaction};
use uuid::Uuid;

use crate::domain::entities::social::{
    FriendProfile, FriendRequestList, FriendRequestPreview, RelationshipStatus,
};
use crate::domain::error::AppError;
use crate::domain::ports::friend_repo::FriendRepo;

#[derive(Clone)]
pub struct PgFriendRepo {
    pool: PgPool,
}

impl PgFriendRepo {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    fn ordered_pair(left: Uuid, right: Uuid) -> (Uuid, Uuid) {
        if left < right {
            (left, right)
        } else {
            (right, left)
        }
    }

    async fn clear_non_block_relations(
        tx: &mut Transaction<'_, Postgres>,
        left: Uuid,
        right: Uuid,
    ) -> Result<(), AppError> {
        let (user_low_id, user_high_id) = Self::ordered_pair(left, right);

        sqlx::query(
            r#"
            DELETE FROM friend_requests
            WHERE (requester_id = $1 AND recipient_id = $2)
               OR (requester_id = $2 AND recipient_id = $1)
            "#,
        )
        .bind(left)
        .bind(right)
        .execute(&mut **tx)
        .await?;

        sqlx::query(
            r#"
            DELETE FROM friendships
            WHERE user_low_id = $1 AND user_high_id = $2
            "#,
        )
        .bind(user_low_id)
        .bind(user_high_id)
        .execute(&mut **tx)
        .await?;

        sqlx::query(
            r#"
            DELETE FROM friend_chats
            WHERE user_low_id = $1 AND user_high_id = $2
            "#,
        )
        .bind(user_low_id)
        .bind(user_high_id)
        .execute(&mut **tx)
        .await?;

        Ok(())
    }
}

#[derive(sqlx::FromRow)]
struct RelationshipStatusRow {
    blocked_by_me: bool,
    blocked_by_them: bool,
    is_friend: bool,
    has_outgoing_request: bool,
    has_incoming_request: bool,
}

#[derive(sqlx::FromRow)]
struct FriendProfileRow {
    id: Uuid,
    username: String,
    email: String,
    joined_at: DateTime<Utc>,
}

#[derive(sqlx::FromRow)]
struct FriendRequestPreviewRow {
    id: Uuid,
    username: String,
    email: String,
    requested_at: DateTime<Utc>,
}

impl From<FriendProfileRow> for FriendProfile {
    fn from(row: FriendProfileRow) -> Self {
        Self {
            id: row.id,
            username: row.username,
            email: row.email,
            joined_at: row.joined_at,
        }
    }
}

impl From<FriendRequestPreviewRow> for FriendRequestPreview {
    fn from(row: FriendRequestPreviewRow) -> Self {
        Self {
            id: row.id,
            username: row.username,
            email: row.email,
            requested_at: row.requested_at,
        }
    }
}

#[async_trait]
impl FriendRepo for PgFriendRepo {
    async fn relationship_status(
        &self,
        user_id: Uuid,
        other_user_id: Uuid,
    ) -> Result<RelationshipStatus, AppError> {
        let (user_low_id, user_high_id) = Self::ordered_pair(user_id, other_user_id);

        let row = sqlx::query_as::<_, RelationshipStatusRow>(
            r#"
            SELECT
                EXISTS(
                    SELECT 1
                    FROM user_blocks
                    WHERE blocker_id = $1 AND blocked_id = $2
                ) AS blocked_by_me,
                EXISTS(
                    SELECT 1
                    FROM user_blocks
                    WHERE blocker_id = $2 AND blocked_id = $1
                ) AS blocked_by_them,
                EXISTS(
                    SELECT 1
                    FROM friendships
                    WHERE user_low_id = $3 AND user_high_id = $4
                ) AS is_friend,
                EXISTS(
                    SELECT 1
                    FROM friend_requests
                    WHERE requester_id = $1 AND recipient_id = $2
                ) AS has_outgoing_request,
                EXISTS(
                    SELECT 1
                    FROM friend_requests
                    WHERE requester_id = $2 AND recipient_id = $1
                ) AS has_incoming_request
            "#,
        )
        .bind(user_id)
        .bind(other_user_id)
        .bind(user_low_id)
        .bind(user_high_id)
        .fetch_one(&self.pool)
        .await?;

        let status = if row.blocked_by_me {
            RelationshipStatus::Blocked
        } else if row.blocked_by_them {
            RelationshipStatus::BlockedBy
        } else if row.is_friend {
            RelationshipStatus::Friends
        } else if row.has_outgoing_request {
            RelationshipStatus::OutgoingRequest
        } else if row.has_incoming_request {
            RelationshipStatus::IncomingRequest
        } else {
            RelationshipStatus::None
        };

        Ok(status)
    }

    async fn create_request(&self, requester_id: Uuid, recipient_id: Uuid) -> Result<(), AppError> {
        let result = sqlx::query(
            r#"
            INSERT INTO friend_requests (requester_id, recipient_id)
            VALUES ($1, $2)
            ON CONFLICT (requester_id, recipient_id) DO NOTHING
            "#,
        )
        .bind(requester_id)
        .bind(recipient_id)
        .execute(&self.pool)
        .await?;

        if result.rows_affected() == 0 {
            Err(AppError::Conflict(
                "Do'stlik so'rovi avval yuborilgan".to_string(),
            ))
        } else {
            Ok(())
        }
    }

    async fn accept_request(
        &self,
        requester_id: Uuid,
        recipient_id: Uuid,
    ) -> Result<Option<FriendProfile>, AppError> {
        let mut tx = self.pool.begin().await?;

        let request_exists = sqlx::query_scalar::<_, bool>(
            r#"
            SELECT EXISTS(
                SELECT 1
                FROM friend_requests
                WHERE requester_id = $1 AND recipient_id = $2
            )
            "#,
        )
        .bind(requester_id)
        .bind(recipient_id)
        .fetch_one(&mut *tx)
        .await?;

        if !request_exists {
            tx.rollback().await?;
            return Ok(None);
        }

        let (user_low_id, user_high_id) = Self::ordered_pair(requester_id, recipient_id);

        sqlx::query(
            r#"
            INSERT INTO friendships (user_low_id, user_high_id)
            VALUES ($1, $2)
            ON CONFLICT (user_low_id, user_high_id) DO NOTHING
            "#,
        )
        .bind(user_low_id)
        .bind(user_high_id)
        .execute(&mut *tx)
        .await?;

        sqlx::query(
            r#"
            INSERT INTO friend_chats (user_low_id, user_high_id)
            VALUES ($1, $2)
            ON CONFLICT (user_low_id, user_high_id) DO NOTHING
            "#,
        )
        .bind(user_low_id)
        .bind(user_high_id)
        .execute(&mut *tx)
        .await?;

        sqlx::query(
            r#"
            DELETE FROM friend_requests
            WHERE (requester_id = $1 AND recipient_id = $2)
               OR (requester_id = $2 AND recipient_id = $1)
            "#,
        )
        .bind(requester_id)
        .bind(recipient_id)
        .execute(&mut *tx)
        .await?;

        let row = sqlx::query_as::<_, FriendProfileRow>(
            r#"
            SELECT u.id, u.username, u.email, f.created_at AS joined_at
            FROM friendships f
            JOIN users u ON u.id = $1
            WHERE f.user_low_id = $2 AND f.user_high_id = $3
            "#,
        )
        .bind(requester_id)
        .bind(user_low_id)
        .bind(user_high_id)
        .fetch_one(&mut *tx)
        .await?;

        tx.commit().await?;

        Ok(Some(row.into()))
    }

    async fn list_friends(
        &self,
        user_id: Uuid,
        limit: i64,
        skip: i64,
    ) -> Result<Vec<FriendProfile>, AppError> {
        let rows = sqlx::query_as::<_, FriendProfileRow>(
            r#"
            SELECT
                u.id,
                u.username,
                u.email,
                f.created_at AS joined_at
            FROM friendships f
            JOIN users u
                ON u.id = CASE
                    WHEN f.user_low_id = $1 THEN f.user_high_id
                    ELSE f.user_low_id
                END
            WHERE f.user_low_id = $1 OR f.user_high_id = $1
            ORDER BY f.created_at DESC
            LIMIT $2 OFFSET $3
            "#,
        )
        .bind(user_id)
        .bind(limit)
        .bind(skip)
        .fetch_all(&self.pool)
        .await?;

        Ok(rows.into_iter().map(FriendProfile::from).collect())
    }

    async fn list_requests(&self, user_id: Uuid) -> Result<FriendRequestList, AppError> {
        let incoming = sqlx::query_as::<_, FriendRequestPreviewRow>(
            r#"
            SELECT u.id, u.username, u.email, fr.created_at AS requested_at
            FROM friend_requests fr
            JOIN users u ON u.id = fr.requester_id
            WHERE fr.recipient_id = $1
            ORDER BY fr.created_at DESC
            "#,
        )
        .bind(user_id)
        .fetch_all(&self.pool)
        .await?;

        let outgoing = sqlx::query_as::<_, FriendRequestPreviewRow>(
            r#"
            SELECT u.id, u.username, u.email, fr.created_at AS requested_at
            FROM friend_requests fr
            JOIN users u ON u.id = fr.recipient_id
            WHERE fr.requester_id = $1
            ORDER BY fr.created_at DESC
            "#,
        )
        .bind(user_id)
        .fetch_all(&self.pool)
        .await?;

        Ok(FriendRequestList {
            incoming: incoming
                .into_iter()
                .map(FriendRequestPreview::from)
                .collect(),
            outgoing: outgoing
                .into_iter()
                .map(FriendRequestPreview::from)
                .collect(),
        })
    }

    async fn block_user(&self, blocker_id: Uuid, blocked_id: Uuid) -> Result<(), AppError> {
        let mut tx = self.pool.begin().await?;

        sqlx::query(
            r#"
            INSERT INTO user_blocks (blocker_id, blocked_id)
            VALUES ($1, $2)
            ON CONFLICT (blocker_id, blocked_id) DO NOTHING
            "#,
        )
        .bind(blocker_id)
        .bind(blocked_id)
        .execute(&mut *tx)
        .await?;

        Self::clear_non_block_relations(&mut tx, blocker_id, blocked_id).await?;
        tx.commit().await?;

        Ok(())
    }

    async fn delete_friendship(&self, user_id: Uuid, friend_id: Uuid) -> Result<bool, AppError> {
        let mut tx = self.pool.begin().await?;
        let (user_low_id, user_high_id) = Self::ordered_pair(user_id, friend_id);

        sqlx::query(
            r#"
            DELETE FROM friend_requests
            WHERE (requester_id = $1 AND recipient_id = $2)
               OR (requester_id = $2 AND recipient_id = $1)
            "#,
        )
        .bind(user_id)
        .bind(friend_id)
        .execute(&mut *tx)
        .await?;

        sqlx::query(
            r#"
            DELETE FROM friend_chats
            WHERE user_low_id = $1 AND user_high_id = $2
            "#,
        )
        .bind(user_low_id)
        .bind(user_high_id)
        .execute(&mut *tx)
        .await?;

        let deleted = sqlx::query(
            r#"
            DELETE FROM friendships
            WHERE user_low_id = $1 AND user_high_id = $2
            "#,
        )
        .bind(user_low_id)
        .bind(user_high_id)
        .execute(&mut *tx)
        .await?;

        tx.commit().await?;

        Ok(deleted.rows_affected() > 0)
    }
}
