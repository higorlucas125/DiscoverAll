use axum::extract::{Extension, Request};
use axum::http::StatusCode;
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};
use axum::Json;
use serde::Serialize;

use crate::infrastructure::jwt::jwt_service::{JwtClaims, JwtService};
use std::sync::Arc;

#[derive(Debug, Clone, Serialize)]
pub struct AuthenticatedUser {
    pub user_id: String,
    pub email: String,
    pub name: String,
    pub role: String,
}

impl From<JwtClaims> for AuthenticatedUser {
    fn from(claims: JwtClaims) -> Self {
        Self {
            user_id: claims.sub,
            email: claims.email,
            name: claims.name,
            role: claims.role,
        }
    }
}

/// Extracts and validates JWT from Authorization header
pub async fn auth_middleware(
    Extension(jwt_service): Extension<Arc<JwtService>>,
    mut req: Request,
    next: Next,
) -> Response {
    let auth_header = req
        .headers()
        .get("Authorization")
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.strip_prefix("Bearer "))
        .map(|s| s.to_string());

    let token = match auth_header {
        Some(token) => token,
        None => {
            return (
                StatusCode::UNAUTHORIZED,
                Json(serde_json::json!({
                    "error": "UNAUTHORIZED",
                    "message": "Missing Authorization header",
                    "status": 401
                })),
            )
                .into_response();
        }
    };

    match jwt_service.validate_token(&token) {
        Ok(claims) => {
            let user: AuthenticatedUser = claims.into();
            req.extensions_mut().insert(user);
            next.run(req).await
        }
        Err(e) => {
            let (status, msg) = match e {
                crate::domain::errors::DomainError::TokenExpired => {
                    (StatusCode::UNAUTHORIZED, "Token has expired")
                }
                _ => (StatusCode::UNAUTHORIZED, "Invalid token"),
            };
            (
                status,
                Json(serde_json::json!({
                    "error": "UNAUTHORIZED",
                    "message": msg,
                    "status": status.as_u16()
                })),
            )
                .into_response()
        }
    }
}
