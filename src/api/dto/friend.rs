use std::borrow::Cow;

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use validator::{Validate, ValidationError};

use crate::domain::entities::social::{
    FriendProfile, FriendRequestList, FriendRequestPreview, FriendSearchResult,
};

fn validation_error(code: &'static str, message: &'static str) -> ValidationError {
    let mut error = ValidationError::new(code);
    error.message = Some(Cow::Borrowed(message));
    error
}

fn validate_email_field(email: &str) -> Result<(), ValidationError> {
    let email = email.trim();

    if email.is_empty() {
        return Err(validation_error("required", "email bo'lishi shart"));
    }
    if !validator::validate_email(email) {
        return Err(validation_error(
            "email",
            "email noto'g'ri formatda bo'lishi kerak",
        ));
    }

    Ok(())
}

#[derive(Debug, Deserialize, Validate)]
pub struct FriendEmailDto {
    #[serde(default)]
    #[validate(custom = "validate_email_field")]
    pub email: String,
}

#[derive(Debug, Deserialize)]
pub struct FriendIdDto {
    pub id: Uuid,
}

#[derive(Debug, Deserialize)]
pub struct FriendListQuery {
    pub limit: Option<i64>,
    pub skip: Option<i64>,
}

#[derive(Debug, Serialize)]
pub struct FriendDto {
    pub id: Uuid,
    pub username: String,
    pub email: String,
    pub joined_at: DateTime<Utc>,
}

impl From<FriendProfile> for FriendDto {
    fn from(friend: FriendProfile) -> Self {
        Self {
            id: friend.id,
            username: friend.username,
            email: friend.email,
            joined_at: friend.joined_at,
        }
    }
}

#[derive(Debug, Serialize)]
pub struct FriendSearchResultDto {
    pub id: Uuid,
    pub username: String,
    pub email: String,
    pub status: &'static str,
}

impl From<FriendSearchResult> for FriendSearchResultDto {
    fn from(result: FriendSearchResult) -> Self {
        Self {
            id: result.id,
            username: result.username,
            email: result.email,
            status: result.status.as_str(),
        }
    }
}

#[derive(Debug, Serialize)]
pub struct FriendRequestDto {
    pub id: Uuid,
    pub username: String,
    pub email: String,
    pub requested_at: DateTime<Utc>,
}

impl From<FriendRequestPreview> for FriendRequestDto {
    fn from(request: FriendRequestPreview) -> Self {
        Self {
            id: request.id,
            username: request.username,
            email: request.email,
            requested_at: request.requested_at,
        }
    }
}

#[derive(Debug, Serialize)]
pub struct FriendListResponse {
    pub items: Vec<FriendDto>,
}

#[derive(Debug, Serialize)]
pub struct FriendRequestListResponse {
    pub incoming: Vec<FriendRequestDto>,
    pub outgoing: Vec<FriendRequestDto>,
}

impl From<FriendRequestList> for FriendRequestListResponse {
    fn from(list: FriendRequestList) -> Self {
        Self {
            incoming: list
                .incoming
                .into_iter()
                .map(FriendRequestDto::from)
                .collect(),
            outgoing: list
                .outgoing
                .into_iter()
                .map(FriendRequestDto::from)
                .collect(),
        }
    }
}
