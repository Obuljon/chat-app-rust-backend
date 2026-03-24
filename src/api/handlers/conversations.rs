use actix_web::{web, HttpResponse};
use serde::Serialize;
use tracing::instrument;
use uuid::Uuid;
use validator::Validate;

use crate::api::dto::conversation::{
    ConversationDto, ConversationListResponse, CreateConversationDto, ListConversationsQuery,
    UpdateConversationDto,
};
use crate::api::middleware::auth::AuthUser;
use crate::api::AppState;
use crate::domain::error::AppError;
use crate::shared::response::ApiResponse;

const DEFAULT_LIMIT: i64 = 20;
const MAX_LIMIT: i64 = 100;

#[derive(Serialize)]
struct StatusResponse {
    status: &'static str,
}

#[instrument(skip(state, query), fields(user_id = %user.user_id, cursor = ?query.cursor, limit = ?query.limit))]
pub async fn list(
    query: web::Query<ListConversationsQuery>,
    state: web::Data<AppState>,
    user: web::ReqData<AuthUser>,
) -> Result<HttpResponse, AppError> {
    let limit = match query.limit {
        Some(value) if value > 0 => value.min(MAX_LIMIT),
        _ => DEFAULT_LIMIT,
    };

    let conversations = state
        .conversations
        .list(user.user_id, query.cursor, limit)
        .await?;

    let items: Vec<ConversationDto> =
        conversations.into_iter().map(ConversationDto::from).collect();
    let next_cursor = items.last().map(|item| item.id);

    Ok(HttpResponse::Ok().json(ApiResponse::ok(ConversationListResponse {
        items,
        next_cursor,
    })))
}

#[instrument(skip(state, payload), fields(user_id = %user.user_id))]
pub async fn create(
    payload: web::Json<CreateConversationDto>,
    state: web::Data<AppState>,
    user: web::ReqData<AuthUser>,
) -> Result<HttpResponse, AppError> {
    let dto = payload.into_inner();
    dto.validate()?;

    let conversation = state
        .conversations
        .create(user.user_id, dto.title, dto.model, dto.system_prompt)
        .await?;

    Ok(HttpResponse::Created().json(ApiResponse::ok(ConversationDto::from(
        conversation,
    ))))
}

#[instrument(skip(state), fields(user_id = %user.user_id, conversation_id = %conversation_id))]
pub async fn get(
    conversation_id: web::Path<Uuid>,
    state: web::Data<AppState>,
    user: web::ReqData<AuthUser>,
) -> Result<HttpResponse, AppError> {
    let conversation = state
        .conversations
        .get(user.user_id, conversation_id.into_inner())
        .await?;

    Ok(HttpResponse::Ok().json(ApiResponse::ok(ConversationDto::from(
        conversation,
    ))))
}

#[instrument(skip(state, payload), fields(user_id = %user.user_id, conversation_id = %conversation_id))]
pub async fn update(
    conversation_id: web::Path<Uuid>,
    payload: web::Json<UpdateConversationDto>,
    state: web::Data<AppState>,
    user: web::ReqData<AuthUser>,
) -> Result<HttpResponse, AppError> {
    let dto = payload.into_inner();
    dto.validate()?;
    if dto.is_empty() {
        return Err(AppError::Validation(
            "At least one field must be provided".to_string(),
        ));
    }

    let conversation = state
        .conversations
        .update(
            user.user_id,
            conversation_id.into_inner(),
            dto.title,
            dto.model,
            dto.system_prompt,
            dto.is_archived,
        )
        .await?;

    Ok(HttpResponse::Ok().json(ApiResponse::ok(ConversationDto::from(
        conversation,
    ))))
}

#[instrument(skip(state), fields(user_id = %user.user_id, conversation_id = %conversation_id))]
pub async fn delete(
    conversation_id: web::Path<Uuid>,
    state: web::Data<AppState>,
    user: web::ReqData<AuthUser>,
) -> Result<HttpResponse, AppError> {
    state
        .conversations
        .delete(user.user_id, conversation_id.into_inner())
        .await?;

    Ok(HttpResponse::Ok().json(ApiResponse::ok(StatusResponse {
        status: "ok",
    })))
}
