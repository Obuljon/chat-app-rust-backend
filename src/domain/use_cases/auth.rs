use std::sync::Arc;

use argon2::password_hash::{PasswordHash, PasswordHasher, PasswordVerifier, SaltString};
use argon2::Argon2;
use rand_core::OsRng;
use tracing::instrument;
use uuid::Uuid;

use crate::domain::entities::user::User;
use crate::domain::error::AppError;
use crate::domain::ports::user_repo::UserRepo;

#[derive(Clone)]
pub struct AuthUseCase {
    user_repo: Arc<dyn UserRepo>,
}

impl AuthUseCase {
    pub fn new(user_repo: Arc<dyn UserRepo>) -> Self {
        Self { user_repo }
    }

    #[instrument(skip(self, password))]
    pub async fn register(
        &self,
        username: &str,
        email: &str,
        password: &str,
    ) -> Result<User, AppError> {
        if self.user_repo.find_by_email(email).await?.is_some() {
            return Err(AppError::Conflict("Email already in use".to_string()));
        }
        if self
            .user_repo
            .find_by_username(username)
            .await?
            .is_some()
        {
            return Err(AppError::Conflict("Username already in use".to_string()));
        }

        let salt = SaltString::generate(&mut OsRng);
        let password_hash = Argon2::default()
            .hash_password(password.as_bytes(), &salt)
            .map_err(|err| AppError::Internal(anyhow::anyhow!(err)))?
            .to_string();

        self.user_repo
            .create(username, email, &password_hash)
            .await
    }

    #[instrument(skip(self, password))]
    pub async fn authenticate(&self, email: &str, password: &str) -> Result<User, AppError> {
        let user = self
            .user_repo
            .find_by_email(email)
            .await?
            .ok_or_else(|| AppError::Unauthorized("Invalid credentials".to_string()))?;

        Self::ensure_active(&user)?;

        let parsed_hash = PasswordHash::new(&user.password_hash)
            .map_err(|err| AppError::Internal(anyhow::anyhow!(err)))?;

        Argon2::default()
            .verify_password(password.as_bytes(), &parsed_hash)
            .map_err(|_| AppError::Unauthorized("Invalid credentials".to_string()))?;

        Ok(user)
    }

    #[instrument(skip(self))]
    pub async fn fetch_active_user(&self, user_id: Uuid) -> Result<User, AppError> {
        let user = self
            .user_repo
            .find_by_id(user_id)
            .await?
            .ok_or_else(|| AppError::Unauthorized("Invalid credentials".to_string()))?;

        Self::ensure_active(&user)?;

        Ok(user)
    }

    fn ensure_active(user: &User) -> Result<(), AppError> {
        if user.is_active {
            Ok(())
        } else {
            Err(AppError::Unauthorized("Account disabled".to_string()))
        }
    }
}
