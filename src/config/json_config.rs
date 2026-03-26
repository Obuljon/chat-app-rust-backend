use actix_web::{error, http::StatusCode, HttpRequest, HttpResponse};
use serde::Serialize;

#[derive(Serialize)]
pub struct ErrorResponse {
    #[serde(rename = "statusCode")]
    pub status_code: u16,
    pub error: String,
    pub message: String,
}

pub fn json_error_handler(err: error::JsonPayloadError, _req: &HttpRequest) -> error::Error {
    let message = err.to_string();

    let response = ErrorResponse {
        status_code: StatusCode::BAD_REQUEST.as_u16(),
        error: "Bad Request".to_string(),
        message,
    };

    error::InternalError::from_response(err, HttpResponse::BadRequest().json(response)).into()
}
