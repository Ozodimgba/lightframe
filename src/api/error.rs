use crate::runtime::error::RuntimeError;
use axum::{
    Json,
    http::StatusCode,
    response::{IntoResponse, Response},
};
use serde_json::json;

/// API-specific error type
#[derive(Debug)]
pub enum ApiError {
    Runtime(RuntimeError),
    InvalidInput(String),
    NotFound(String),
    InternalError(String),
}

/// Type alias for Results in API handlers
pub type ApiResult<T> = Result<T, ApiError>;

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let (status, error_message) = match self {
            ApiError::Runtime(e) => match e {
                RuntimeError::ComponentNotFound => (StatusCode::NOT_FOUND, e.to_string()),
                RuntimeError::FunctionNotRegistered => (StatusCode::NOT_FOUND, e.to_string()),
                RuntimeError::ModuleNotRegistered => (StatusCode::NOT_FOUND, e.to_string()),
                RuntimeError::MaxFunctionDeplaymentReached => {
                    (StatusCode::SERVICE_UNAVAILABLE, e.to_string())
                }
                RuntimeError::FunctionAlreadyInitialized => (StatusCode::CONFLICT, e.to_string()),
                _ => (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()),
            },
            ApiError::InvalidInput(msg) => (StatusCode::BAD_REQUEST, msg),
            ApiError::NotFound(msg) => (StatusCode::NOT_FOUND, msg),
            ApiError::InternalError(msg) => (StatusCode::INTERNAL_SERVER_ERROR, msg),
        };

        let body = Json(json!({
            "error": error_message,
            "status": status.as_u16(),
        }));

        (status, body).into_response()
    }
}

impl From<RuntimeError> for ApiError {
    fn from(err: RuntimeError) -> Self {
        ApiError::Runtime(err)
    }
}

impl From<std::net::AddrParseError> for ApiError {
    fn from(err: std::net::AddrParseError) -> Self {
        ApiError::InvalidInput(format!("Invalid IP address: {}", err))
    }
}
