use actix_web::{web, HttpResponse};
use chrono::{Duration, Utc};
use jsonwebtoken::{decode, encode, Algorithm, DecodingKey, EncodingKey, Header, Validation};
use serde::{Deserialize, Serialize};
use tracing::{field, instrument};
use uuid::Uuid;
use validator::Validate;

use crate::api::dto::auth::{AuthResponse, LogoutDto, RefreshDto, SignInDto, SignUpDto, UserDto};
use crate::api::AppState;
use crate::domain::error::AppError;
use crate::shared::response::ApiResponse;

#[derive(Serialize)]
struct StatusResponse {
    status: &'static str,
}

#[derive(Serialize, Deserialize)]
struct Claims {
    sub: String,
    exp: usize,
}

fn issue_token(
    user_id: Uuid,
    jwt_secret: &str,
    ttl_minutes: i64,
) -> Result<(String, i64), AppError> {
    let safe_ttl = if ttl_minutes <= 0 { 15 } else { ttl_minutes };
    let expires_at = Utc::now() + Duration::minutes(safe_ttl);
    let exp = expires_at.timestamp();

    if exp <= 0 {
        return Err(AppError::Internal(anyhow::anyhow!(
            "invalid token expiration"
        )));
    }

    let claims = Claims {
        sub: user_id.to_string(),
        exp: exp as usize,
    };

    let token = encode(
        &Header::default(),
        &claims,
        &EncodingKey::from_secret(jwt_secret.as_bytes()),
    )
    .map_err(|err| AppError::Internal(anyhow::anyhow!(err)))?;

    Ok((token, safe_ttl * 60))
}

fn decode_user_id(token: &str, jwt_secret: &str) -> Result<Uuid, AppError> {
    let data = decode::<Claims>(
        token,
        &DecodingKey::from_secret(jwt_secret.as_bytes()),
        &Validation::new(Algorithm::HS256),
    )
    .map_err(|_| AppError::Unauthorized("Invalid token".to_string()))?;

    Uuid::parse_str(&data.claims.sub)
        .map_err(|_| AppError::Unauthorized("Invalid token".to_string()))
}

#[instrument(skip(state, payload), fields(user_id = field::Empty, email = %payload.email))]
pub async fn register(
    payload: web::Json<SignUpDto>,
    state: web::Data<AppState>,
) -> Result<HttpResponse, AppError> {
    let dto = payload.into_inner();
    dto.validate()?;

    let user = state
        .auth
        .register(&dto.username, &dto.email, &dto.password)
        .await?;

    let (token, expires_in) = issue_token(
        user.id,
        &state.jwt_secret,
        state.jwt_access_ttl_minutes,
    )?;

    let response = AuthResponse {
        access_token: token,
        token_type: "Bearer",
        expires_in,
        user: UserDto::from(user),
    };

    Ok(HttpResponse::Created().json(ApiResponse::ok(response)))
}

#[instrument(skip(state, payload), fields(user_id = field::Empty, email = %payload.email))]
pub async fn login(
    payload: web::Json<SignInDto>,
    state: web::Data<AppState>,
) -> Result<HttpResponse, AppError> {
    let dto = payload.into_inner();
    dto.validate()?;

    let user = state.auth.authenticate(&dto.email, &dto.password).await?;

    let (token, expires_in) = issue_token(
        user.id,
        &state.jwt_secret,
        state.jwt_access_ttl_minutes,
    )?;

    let response = AuthResponse {
        access_token: token,
        token_type: "Bearer",
        expires_in,
        user: UserDto::from(user),
    };

    Ok(HttpResponse::Ok().json(ApiResponse::ok(response)))
}

#[instrument(skip(state, payload))]
pub async fn refresh(
    payload: web::Json<RefreshDto>,
    state: web::Data<AppState>,
) -> Result<HttpResponse, AppError> {
    let dto = payload.into_inner();
    dto.validate()?;

    let user_id = decode_user_id(&dto.refresh_token, &state.jwt_secret)?;
    let user = state.auth.fetch_active_user(user_id).await?;

    let (token, expires_in) = issue_token(
        user.id,
        &state.jwt_secret,
        state.jwt_access_ttl_minutes,
    )?;

    let response = AuthResponse {
        access_token: token,
        token_type: "Bearer",
        expires_in,
        user: UserDto::from(user),
    };

    Ok(HttpResponse::Ok().json(ApiResponse::ok(response)))
}

#[instrument(skip(state, payload))]
pub async fn logout(
    payload: web::Json<LogoutDto>,
    state: web::Data<AppState>,
) -> Result<HttpResponse, AppError> {
    let dto = payload.into_inner();
    dto.validate()?;

    let _ = decode_user_id(&dto.refresh_token, &state.jwt_secret)?;

    Ok(HttpResponse::Ok().json(ApiResponse::ok(StatusResponse { status: "ok" })))
}
