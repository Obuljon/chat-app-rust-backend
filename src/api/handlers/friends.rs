use actix_web::{web, HttpResponse};
use serde::Serialize;
use tracing::instrument;
use uuid::Uuid;
use validator::Validate;

use crate::api::dto::friend::{
    FriendDto, FriendEmailDto, FriendIdDto, FriendListQuery, FriendListResponse,
    FriendRequestListResponse, FriendSearchResultDto,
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

#[instrument(skip(state, payload), fields(user_id = %user.user_id, email = %payload.email))]
pub async fn search(
    payload: web::Json<FriendEmailDto>,
    state: web::Data<AppState>,
    user: web::ReqData<AuthUser>,
) -> Result<HttpResponse, AppError> {
    let dto = payload.into_inner();
    dto.validate()?;

    let result = state
        .friends
        .search_by_email(user.user_id, &dto.email)
        .await?;

    Ok(HttpResponse::Ok().json(ApiResponse::ok(FriendSearchResultDto::from(result))))
}

#[instrument(skip(state, payload), fields(user_id = %user.user_id, target_id = %payload.id))]
pub async fn send_request(
    payload: web::Json<FriendIdDto>,
    state: web::Data<AppState>,
    user: web::ReqData<AuthUser>,
) -> Result<HttpResponse, AppError> {
    let dto = payload.into_inner();

    let result = state.friends.send_request(user.user_id, dto.id).await?;

    Ok(HttpResponse::Created().json(ApiResponse::ok(FriendSearchResultDto::from(result))))
}

#[instrument(skip(state), fields(user_id = %user.user_id))]
pub async fn list_requests(
    state: web::Data<AppState>,
    user: web::ReqData<AuthUser>,
) -> Result<HttpResponse, AppError> {
    let requests = state.friends.list_requests(user.user_id).await?;

    Ok(HttpResponse::Ok().json(ApiResponse::ok(FriendRequestListResponse::from(requests))))
}

#[instrument(skip(state, payload), fields(user_id = %user.user_id, requester_id = %payload.id))]
pub async fn accept_request(
    payload: web::Json<FriendIdDto>,
    state: web::Data<AppState>,
    user: web::ReqData<AuthUser>,
) -> Result<HttpResponse, AppError> {
    let dto = payload.into_inner();
    let friend = state.friends.accept_request(user.user_id, dto.id).await?;

    Ok(HttpResponse::Ok().json(ApiResponse::ok(FriendDto::from(friend))))
}

#[instrument(skip(state, query), fields(user_id = %user.user_id, limit = ?query.limit, skip = ?query.skip))]
pub async fn list(
    query: web::Query<FriendListQuery>,
    state: web::Data<AppState>,
    user: web::ReqData<AuthUser>,
) -> Result<HttpResponse, AppError> {
    let limit = match query.limit {
        Some(value) if value > 0 => value.min(MAX_LIMIT),
        _ => DEFAULT_LIMIT,
    };
    let skip = match query.skip {
        Some(value) if value > 0 => value,
        _ => 0,
    };

    let items = state
        .friends
        .list_friends(user.user_id, limit, skip)
        .await?
        .into_iter()
        .map(FriendDto::from)
        .collect();

    Ok(HttpResponse::Ok().json(ApiResponse::ok(FriendListResponse { items })))
}

#[instrument(skip(state, payload), fields(user_id = %user.user_id, blocked_id = %payload.id))]
pub async fn block(
    payload: web::Json<FriendIdDto>,
    state: web::Data<AppState>,
    user: web::ReqData<AuthUser>,
) -> Result<HttpResponse, AppError> {
    let dto = payload.into_inner();
    let result = state.friends.block_user(user.user_id, dto.id).await?;

    Ok(HttpResponse::Ok().json(ApiResponse::ok(FriendSearchResultDto::from(result))))
}

#[instrument(skip(state), fields(user_id = %user.user_id, friend_id = %friend_id))]
pub async fn delete(
    friend_id: web::Path<Uuid>,
    state: web::Data<AppState>,
    user: web::ReqData<AuthUser>,
) -> Result<HttpResponse, AppError> {
    state
        .friends
        .delete_friend(user.user_id, friend_id.into_inner())
        .await?;

    Ok(HttpResponse::Ok().json(ApiResponse::ok(StatusResponse { status: "removed" })))
}
