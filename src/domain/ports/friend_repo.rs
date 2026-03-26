use async_trait::async_trait;
use uuid::Uuid;

use crate::domain::entities::social::{FriendProfile, FriendRequestList, RelationshipStatus};
use crate::domain::error::AppError;

#[async_trait]
pub trait FriendRepo: Send + Sync {
    async fn relationship_status(
        &self,
        user_id: Uuid,
        other_user_id: Uuid,
    ) -> Result<RelationshipStatus, AppError>;

    async fn create_request(&self, requester_id: Uuid, recipient_id: Uuid) -> Result<(), AppError>;

    async fn accept_request(
        &self,
        requester_id: Uuid,
        recipient_id: Uuid,
    ) -> Result<Option<FriendProfile>, AppError>;

    async fn list_friends(
        &self,
        user_id: Uuid,
        limit: i64,
        skip: i64,
    ) -> Result<Vec<FriendProfile>, AppError>;

    async fn list_requests(&self, user_id: Uuid) -> Result<FriendRequestList, AppError>;

    async fn block_user(&self, blocker_id: Uuid, blocked_id: Uuid) -> Result<(), AppError>;

    async fn delete_friendship(&self, user_id: Uuid, friend_id: Uuid) -> Result<bool, AppError>;
}
