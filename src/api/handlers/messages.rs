use actix_web::http::header;
use actix_web::{web, HttpResponse};
use serde::Serialize;
use tracing::{field, instrument};
use uuid::Uuid;
use validator::Validate;

use crate::api::dto::message::{
    CreateMessageDto, CreateMessageWithConversationDto, ListMessagesQuery, MessageDto,
    MessageListResponse,
};
use crate::api::middleware::auth::AuthUser;
use crate::api::AppState;
use crate::domain::entities::message::Message;
use crate::domain::error::AppError;
use crate::shared::response::ApiResponse;

const DEFAULT_LIMIT: i64 = 50;
const MAX_LIMIT: i64 = 100;

#[derive(Serialize)]
struct StatusResponse {
    status: &'static str,
}

fn build_sse_response(message: Message) -> Result<HttpResponse, AppError> {
    let created = ApiResponse::ok(MessageDto::from(message));
    let done = ApiResponse::ok(StatusResponse { status: "ok" });

    let created_json =
        serde_json::to_string(&created).map_err(|err| AppError::Internal(anyhow::anyhow!(err)))?;
    let done_json =
        serde_json::to_string(&done).map_err(|err| AppError::Internal(anyhow::anyhow!(err)))?;

    let stream = futures::stream::iter(vec![
        Ok::<_, actix_web::Error>(web::Bytes::from(format!(
            "event: message.created\ndata: {created_json}\n\n"
        ))),
        Ok::<_, actix_web::Error>(web::Bytes::from(format!(
            "event: done\ndata: {done_json}\n\n"
        ))),
    ]);

    Ok(HttpResponse::Ok()
        .insert_header((header::CONTENT_TYPE, "text/event-stream"))
        .insert_header((header::CACHE_CONTROL, "no-cache"))
        .insert_header((header::CONNECTION, "keep-alive"))
        .streaming(stream))
}

#[instrument(skip(state, query), fields(conversation_id = %conversation_id, user_id = %user.user_id, cursor = ?query.cursor, limit = ?query.limit))]
pub async fn list(
    conversation_id: web::Path<Uuid>,
    query: web::Query<ListMessagesQuery>,
    state: web::Data<AppState>,
    user: web::ReqData<AuthUser>,
) -> Result<HttpResponse, AppError> {
    let limit = match query.limit {
        Some(value) if value > 0 => value.min(MAX_LIMIT),
        _ => DEFAULT_LIMIT,
    };

    let messages = state
        .send_message
        .list_messages(
            conversation_id.into_inner(),
            user.user_id,
            query.cursor,
            limit,
        )
        .await?;

    let items: Vec<MessageDto> = messages.into_iter().map(MessageDto::from).collect();
    let next_cursor = items.last().map(|item| item.id);

    Ok(HttpResponse::Ok().json(ApiResponse::ok(MessageListResponse { items, next_cursor })))
}

#[instrument(skip(state, payload), fields(conversation_id = %conversation_id, user_id = %user.user_id))]
pub async fn send(
    conversation_id: web::Path<Uuid>,
    payload: web::Json<CreateMessageDto>,
    state: web::Data<AppState>,
    user: web::ReqData<AuthUser>,
) -> Result<HttpResponse, AppError> {
    let dto = payload.into_inner();
    dto.validate()?;

    let message = state
        .send_message
        .execute(conversation_id.into_inner(), user.user_id, dto.content)
        .await?;

    build_sse_response(message)
}

#[instrument(skip(state, payload), fields(conversation_id = field::Empty, user_id = %user.user_id))]
pub async fn send_root(
    payload: web::Json<CreateMessageWithConversationDto>,
    state: web::Data<AppState>,
    user: web::ReqData<AuthUser>,
) -> Result<HttpResponse, AppError> {
    let dto = payload.into_inner();
    dto.validate()?;

    let conversation_id = dto.conversation_id;
    tracing::Span::current().record("conversation_id", &field::display(conversation_id));

    let message = state
        .send_message
        .execute(conversation_id, user.user_id, dto.content)
        .await?;

    build_sse_response(message)
}
