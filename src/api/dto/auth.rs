use std::borrow::Cow;

use serde::{Deserialize, Serialize};
use uuid::Uuid;
use validator::{Validate, ValidationError};

use crate::domain::entities::user::User;

fn validation_error(code: &'static str, message: &'static str) -> ValidationError {
    let mut error = ValidationError::new(code);
    error.message = Some(Cow::Borrowed(message));
    error
}

fn validate_username(username: &str) -> Result<(), ValidationError> {
    let username = username.trim();
    let length = username.chars().count();

    if username.is_empty() {
        return Err(validation_error("required", "username bo'lishi shart"));
    }
    if length < 3 {
        return Err(validation_error(
            "length",
            "username kamida 3 ta belgidan iborat bo'lishi kerak",
        ));
    }
    if length > 50 {
        return Err(validation_error(
            "length",
            "username ko'pi bilan 50 ta belgidan iborat bo'lishi kerak",
        ));
    }

    Ok(())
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

fn validate_password(password: &str) -> Result<(), ValidationError> {
    let length = password.chars().count();

    if password.is_empty() {
        return Err(validation_error("required", "password bo'lishi shart"));
    }
    if length < 8 {
        return Err(validation_error(
            "length",
            "password kamida 8 ta belgidan iborat bo'lishi kerak",
        ));
    }
    if length > 200 {
        return Err(validation_error(
            "length",
            "password ko'pi bilan 200 ta belgidan iborat bo'lishi kerak",
        ));
    }

    Ok(())
}

fn validate_refresh_token(token: &str) -> Result<(), ValidationError> {
    let length = token.chars().count();

    if token.is_empty() {
        return Err(validation_error("required", "refresh_token bo'lishi shart"));
    }
    if length < 10 {
        return Err(validation_error(
            "length",
            "refresh_token kamida 10 ta belgidan iborat bo'lishi kerak",
        ));
    }
    if length > 4096 {
        return Err(validation_error(
            "length",
            "refresh_token ko'pi bilan 4096 ta belgidan iborat bo'lishi kerak",
        ));
    }

    Ok(())
}

#[derive(Debug, Deserialize, Validate)]
pub struct SignUpDto {
    #[serde(default)]
    #[validate(custom = "validate_username")]
    pub username: String,
    #[serde(default)]
    #[validate(custom = "validate_email_field")]
    pub email: String,
    #[serde(default)]
    #[validate(custom = "validate_password")]
    pub password: String,
}

#[derive(Debug, Deserialize, Validate)]
pub struct SignInDto {
    #[serde(default)]
    #[validate(custom = "validate_email_field")]
    pub email: String,
    #[serde(default)]
    #[validate(custom = "validate_password")]
    pub password: String,
}

#[derive(Debug, Deserialize, Validate)]
pub struct RefreshDto {
    #[serde(default)]
    #[validate(custom = "validate_refresh_token")]
    pub refresh_token: String,
}

#[derive(Debug, Deserialize, Validate)]
pub struct LogoutDto {
    #[serde(default)]
    #[validate(custom = "validate_refresh_token")]
    pub refresh_token: String,
}

#[derive(Debug, Serialize)]
pub struct UserDto {
    pub id: Uuid,
    pub username: String,
    pub email: String,
}

impl From<User> for UserDto {
    fn from(user: User) -> Self {
        Self {
            id: user.id,
            username: user.username,
            email: user.email,
        }
    }
}

#[derive(Debug, Serialize)]
pub struct AuthResponse {
    pub access_token: String,
    pub token_type: &'static str,
    pub expires_in: i64,
    pub user: UserDto,
}
