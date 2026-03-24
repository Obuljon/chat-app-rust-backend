use serde::Serialize;

#[derive(Serialize)]
pub struct ApiResponse<T: Serialize> {
    success: bool,
    data: Option<T>,
    error: Option<ErrorDetail>,
}

#[derive(Serialize)]
pub struct ErrorDetail {
    code: &'static str,
    message: String,
}

impl<T: Serialize> ApiResponse<T> {
    pub fn ok(data: T) -> Self {
        Self {
            success: true,
            data: Some(data),
            error: None,
        }
    }
}

impl ApiResponse<()> {
    pub fn error(code: &'static str, message: String) -> Self {
        Self {
            success: false,
            data: None,
            error: Some(ErrorDetail { code, message }),
        }
    }
}
