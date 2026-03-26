use std::sync::Arc;

use tracing::instrument;
use uuid::Uuid;

use crate::domain::entities::social::{
    FriendProfile, FriendRequestList, FriendSearchResult, RelationshipStatus,
};
use crate::domain::entities::user::User;
use crate::domain::error::AppError;
use crate::domain::ports::friend_repo::FriendRepo;
use crate::domain::ports::user_repo::UserRepo;

#[derive(Clone)]
pub struct FriendUseCase {
    user_repo: Arc<dyn UserRepo>,
    friend_repo: Arc<dyn FriendRepo>,
}

impl FriendUseCase {
    pub fn new(user_repo: Arc<dyn UserRepo>, friend_repo: Arc<dyn FriendRepo>) -> Self {
        Self {
            user_repo,
            friend_repo,
        }
    }

    #[instrument(skip(self))]
    pub async fn search_by_email(
        &self,
        user_id: Uuid,
        email: &str,
    ) -> Result<FriendSearchResult, AppError> {
        let user = self.load_user_by_email(email).await?;
        Self::ensure_not_self(user_id, user.id)?;

        let status = self
            .friend_repo
            .relationship_status(user_id, user.id)
            .await?;
        Ok(Self::search_result(user, status))
    }

    #[instrument(skip(self))]
    pub async fn send_request(
        &self,
        requester_id: Uuid,
        recipient_id: Uuid,
    ) -> Result<FriendSearchResult, AppError> {
        let target = self.load_user_by_id(recipient_id).await?;
        Self::ensure_not_self(requester_id, target.id)?;

        match self
            .friend_repo
            .relationship_status(requester_id, target.id)
            .await?
        {
            RelationshipStatus::None => {
                self.friend_repo
                    .create_request(requester_id, target.id)
                    .await?;
                Ok(Self::search_result(
                    target,
                    RelationshipStatus::OutgoingRequest,
                ))
            }
            RelationshipStatus::Friends => Err(AppError::Conflict(
                "Sizlar allaqachon do'stsizlar".to_string(),
            )),
            RelationshipStatus::OutgoingRequest => Err(AppError::Conflict(
                "Do'stlik so'rovi avval yuborilgan".to_string(),
            )),
            RelationshipStatus::IncomingRequest => Err(AppError::Conflict(
                "Bu foydalanuvchi sizga allaqachon so'rov yuborgan".to_string(),
            )),
            RelationshipStatus::Blocked => Err(AppError::Conflict(
                "Avval blokni olib tashlang, keyin qayta urinib ko'ring".to_string(),
            )),
            RelationshipStatus::BlockedBy => Err(AppError::Conflict(
                "Bu foydalanuvchi bilan do'stlashib bo'lmaydi".to_string(),
            )),
        }
    }

    #[instrument(skip(self))]
    pub async fn accept_request(
        &self,
        user_id: Uuid,
        requester_id: Uuid,
    ) -> Result<FriendProfile, AppError> {
        let requester = self.load_user_by_id(requester_id).await?;
        Self::ensure_not_self(user_id, requester.id)?;

        match self
            .friend_repo
            .relationship_status(user_id, requester.id)
            .await?
        {
            RelationshipStatus::IncomingRequest => self
                .friend_repo
                .accept_request(requester.id, user_id)
                .await?
                .ok_or_else(|| AppError::NotFound("Do'stlik so'rovi topilmadi".to_string())),
            RelationshipStatus::Friends => Err(AppError::Conflict(
                "Sizlar allaqachon do'stsizlar".to_string(),
            )),
            RelationshipStatus::OutgoingRequest => Err(AppError::Conflict(
                "Siz yuborgan so'rovni qabul qilib bo'lmaydi".to_string(),
            )),
            RelationshipStatus::Blocked => Err(AppError::Conflict(
                "Bloklangan foydalanuvchining so'rovini qabul qilib bo'lmaydi".to_string(),
            )),
            RelationshipStatus::BlockedBy => Err(AppError::Conflict(
                "Bu foydalanuvchi bilan do'stlashib bo'lmaydi".to_string(),
            )),
            RelationshipStatus::None => {
                Err(AppError::NotFound("Do'stlik so'rovi topilmadi".to_string()))
            }
        }
    }

    #[instrument(skip(self))]
    pub async fn list_friends(
        &self,
        user_id: Uuid,
        limit: i64,
        skip: i64,
    ) -> Result<Vec<FriendProfile>, AppError> {
        self.friend_repo.list_friends(user_id, limit, skip).await
    }

    #[instrument(skip(self))]
    pub async fn list_requests(&self, user_id: Uuid) -> Result<FriendRequestList, AppError> {
        self.friend_repo.list_requests(user_id).await
    }

    #[instrument(skip(self))]
    pub async fn block_user(
        &self,
        blocker_id: Uuid,
        blocked_id: Uuid,
    ) -> Result<FriendSearchResult, AppError> {
        let target = self.load_user_by_id(blocked_id).await?;
        Self::ensure_not_self(blocker_id, target.id)?;

        self.friend_repo.block_user(blocker_id, target.id).await?;

        Ok(Self::search_result(target, RelationshipStatus::Blocked))
    }

    #[instrument(skip(self))]
    pub async fn delete_friend(&self, user_id: Uuid, friend_id: Uuid) -> Result<(), AppError> {
        let target = self.load_user_by_id(friend_id).await?;
        Self::ensure_not_self(user_id, target.id)?;

        let deleted = self
            .friend_repo
            .delete_friendship(user_id, target.id)
            .await?;
        if deleted {
            Ok(())
        } else {
            Err(AppError::NotFound("Do'st topilmadi".to_string()))
        }
    }

    async fn load_user_by_email(&self, email: &str) -> Result<User, AppError> {
        let email = email.trim();
        let user = self
            .user_repo
            .find_by_email(email)
            .await?
            .ok_or_else(|| AppError::NotFound("Foydalanuvchi topilmadi".to_string()))?;

        Self::ensure_active(&user)?;
        Ok(user)
    }

    async fn load_user_by_id(&self, user_id: Uuid) -> Result<User, AppError> {
        let user = self
            .user_repo
            .find_by_id(user_id)
            .await?
            .ok_or_else(|| AppError::NotFound("Foydalanuvchi topilmadi".to_string()))?;

        Self::ensure_active(&user)?;
        Ok(user)
    }

    fn ensure_not_self(user_id: Uuid, other_user_id: Uuid) -> Result<(), AppError> {
        if user_id == other_user_id {
            Err(AppError::Conflict(
                "O'zingiz uchun bu amalni bajara olmaysiz".to_string(),
            ))
        } else {
            Ok(())
        }
    }

    fn ensure_active(user: &User) -> Result<(), AppError> {
        if user.is_active {
            Ok(())
        } else {
            Err(AppError::Conflict(
                "Nofaol foydalanuvchi bilan bu amalni bajarib bo'lmaydi".to_string(),
            ))
        }
    }

    fn search_result(user: User, status: RelationshipStatus) -> FriendSearchResult {
        FriendSearchResult {
            id: user.id,
            username: user.username,
            email: user.email,
            status,
        }
    }
}
