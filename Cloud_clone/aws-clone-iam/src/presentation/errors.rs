use crate::domain::errors::DomainError;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::Json;
use serde::Serialize;

#[derive(Debug, Serialize)]
pub struct ErrorResponse {
    pub error: String,
    pub message: String,
    pub status: u16,
}

impl ErrorResponse {
    pub fn new(error: &str, message: String, status: u16) -> Self {
        Self {
            error: error.to_string(),
            message,
            status,
        }
    }
}

#[derive(Debug)]
pub struct AppError(pub anyhow::Error);

impl From<DomainError> for AppError {
    fn from(err: DomainError) -> Self {
        AppError(anyhow::anyhow!(err))
    }
}

impl From<anyhow::Error> for AppError {
    fn from(err: anyhow::Error) -> Self {
        AppError(err)
    }
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let (status, error_code, message) = if let Some(domain_err) =
            self.0.downcast_ref::<DomainError>()
        {
            match domain_err {
                DomainError::NotFound(msg) => (StatusCode::NOT_FOUND, "NOT_FOUND", msg.clone()),
                DomainError::AlreadyExists(msg) => (StatusCode::CONFLICT, "CONFLICT", msg.clone()),
                DomainError::InvalidCredentials => (
                    StatusCode::UNAUTHORIZED,
                    "UNAUTHORIZED",
                    "Invalid email or password".to_string(),
                ),
                DomainError::Unauthorized(msg) => {
                    (StatusCode::UNAUTHORIZED, "UNAUTHORIZED", msg.clone())
                }
                DomainError::Forbidden(msg) => (StatusCode::FORBIDDEN, "FORBIDDEN", msg.clone()),
                DomainError::ValidationError(msg) => {
                    (StatusCode::BAD_REQUEST, "VALIDATION_ERROR", msg.clone())
                }
                DomainError::TokenExpired => (
                    StatusCode::UNAUTHORIZED,
                    "TOKEN_EXPIRED",
                    "Token has expired".to_string(),
                ),
                DomainError::InvalidToken(msg) => {
                    (StatusCode::UNAUTHORIZED, "INVALID_TOKEN", msg.clone())
                }
            }
        } else {
            tracing::error!("Internal error: {:?}", self.0);
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                "INTERNAL_ERROR",
                "An internal error occurred".to_string(),
            )
        };

        let body = ErrorResponse::new(error_code, message.clone(), status.as_u16());

        (status, Json(body)).into_response()
    }
}
