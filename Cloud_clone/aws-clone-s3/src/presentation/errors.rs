use crate::domain::errors::S3Error;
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

impl From<S3Error> for AppError {
    fn from(err: S3Error) -> Self {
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
        let (status, error_code, message) =
            if let Some(domain_err) = self.0.downcast_ref::<S3Error>() {
                match domain_err {
                    S3Error::BucketNotFound(msg) => {
                        (StatusCode::NOT_FOUND, "BUCKET_NOT_FOUND", msg.clone())
                    }
                    S3Error::BucketAlreadyExists(msg) => {
                        (StatusCode::CONFLICT, "BUCKET_ALREADY_EXISTS", msg.clone())
                    }
                    S3Error::ObjectNotFound(msg) => {
                        (StatusCode::NOT_FOUND, "OBJECT_NOT_FOUND", msg.clone())
                    }
                    S3Error::BucketNotEmpty(msg) => {
                        (StatusCode::CONFLICT, "BUCKET_NOT_EMPTY", msg.clone())
                    }
                    S3Error::ValidationError(msg) => {
                        (StatusCode::BAD_REQUEST, "VALIDATION_ERROR", msg.clone())
                    }
                    S3Error::Unauthorized(msg) => {
                        (StatusCode::UNAUTHORIZED, "UNAUTHORIZED", msg.clone())
                    }
                    S3Error::Forbidden(msg) => (StatusCode::FORBIDDEN, "FORBIDDEN", msg.clone()),
                    S3Error::ObjectTooLarge { max, actual } => (
                        StatusCode::BAD_REQUEST,
                        "OBJECT_TOO_LARGE",
                        format!(
                            "Object too large: max size is {} bytes, got {} bytes",
                            max, actual
                        ),
                    ),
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
