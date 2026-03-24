use actix_web::HttpResponse;
use serde::Serialize;

use crate::shared::response::ApiResponse;

#[derive(Serialize)]
struct HealthResponse {
    status: &'static str,
}

pub async fn health() -> HttpResponse {
    HttpResponse::Ok().json(ApiResponse::ok(HealthResponse { status: "ok" }))
}
