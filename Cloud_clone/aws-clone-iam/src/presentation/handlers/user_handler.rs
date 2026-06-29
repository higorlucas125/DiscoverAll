use axum::extract::{Extension, Path, State};
use axum::http::StatusCode;
use axum::Json;
use validator::Validate;

use crate::application::use_cases::delete_user::DeleteUserUseCase;
use crate::application::use_cases::get_user::GetUserUseCase;
use crate::application::use_cases::list_users::ListUsersUseCase;
use crate::application::use_cases::update_user::UpdateUserUseCase;
use crate::domain::errors::DomainError;
use crate::presentation::dtos::user_dtos::{UpdateUserRequest, UserListResponse, UserResponse};
use crate::presentation::errors::AppError;
use crate::presentation::middleware::auth_middleware::AuthenticatedUser;
use crate::presentation::routes::AppState;

#[derive(Clone)]
pub struct UserHandler {
    pub get_use_case: GetUserUseCase,
    pub list_use_case: ListUsersUseCase,
    pub update_use_case: UpdateUserUseCase,
    pub delete_use_case: DeleteUserUseCase,
}

impl UserHandler {
    pub fn new(
        get_use_case: GetUserUseCase,
        list_use_case: ListUsersUseCase,
        update_use_case: UpdateUserUseCase,
        delete_use_case: DeleteUserUseCase,
    ) -> Self {
        Self {
            get_use_case,
            list_use_case,
            update_use_case,
            delete_use_case,
        }
    }
}

/// GET /api/v1/iam/users
#[utoipa::path(
    get,
    path = "/api/v1/iam/users",
    responses(
        (status = 200, description = "List of users", body = UserListResponse),
        (status = 403, description = "Forbidden - Admin only"),
    ),
    tag = "users",
)]
pub async fn list_users(
    State(state): State<AppState>,
    Extension(auth): Extension<AuthenticatedUser>,
) -> Result<Json<UserListResponse>, AppError> {
    if auth.role != "admin" {
        return Err(AppError(anyhow::anyhow!(DomainError::Forbidden(
            "Only admins can list users".to_string()
        ))));
    }

    let users = state.user_handler.list_use_case.execute().await?;
    let user_responses: Vec<UserResponse> = users.into_iter().map(UserResponse::from).collect();
    let total = user_responses.len() as u64;

    Ok(Json(UserListResponse {
        users: user_responses,
        total,
    }))
}

/// GET /api/v1/iam/users/{id}
#[utoipa::path(
    get,
    path = "/api/v1/iam/users/{id}",
    params(
        ("id" = String, Path, description = "User ID"),
    ),
    responses(
        (status = 200, description = "User details", body = UserResponse),
        (status = 404, description = "User not found"),
    ),
    tag = "users",
)]
pub async fn get_user(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Extension(auth): Extension<AuthenticatedUser>,
) -> Result<Json<UserResponse>, AppError> {
    if auth.role != "admin" && auth.user_id != id {
        return Err(AppError(anyhow::anyhow!(DomainError::Forbidden(
            "You can only view your own profile".to_string()
        ))));
    }

    let user = state.user_handler.get_use_case.execute(&id).await?;
    Ok(Json(UserResponse::from(user)))
}

/// PUT /api/v1/iam/users/{id}
#[utoipa::path(
    put,
    path = "/api/v1/iam/users/{id}",
    params(
        ("id" = String, Path, description = "User ID"),
    ),
    request_body = UpdateUserRequest,
    responses(
        (status = 200, description = "User updated", body = UserResponse),
        (status = 400, description = "Validation error"),
        (status = 404, description = "User not found"),
    ),
    tag = "users",
)]
pub async fn update_user(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Extension(auth): Extension<AuthenticatedUser>,
    Json(payload): Json<UpdateUserRequest>,
) -> Result<Json<UserResponse>, AppError> {
    if auth.role != "admin" && auth.user_id != id {
        return Err(AppError(anyhow::anyhow!(DomainError::Forbidden(
            "You can only update your own profile".to_string()
        ))));
    }

    payload
        .validate()
        .map_err(|e| AppError(anyhow::anyhow!(DomainError::ValidationError(e.to_string()))))?;

    let user = state
        .user_handler
        .update_use_case
        .execute(&id, payload.name.as_deref(), payload.role.as_deref())
        .await?;

    Ok(Json(UserResponse::from(user)))
}

/// DELETE /api/v1/iam/users/{id}
#[utoipa::path(
    delete,
    path = "/api/v1/iam/users/{id}",
    params(
        ("id" = String, Path, description = "User ID"),
    ),
    responses(
        (status = 204, description = "User deleted"),
        (status = 404, description = "User not found"),
    ),
    tag = "users",
)]
pub async fn delete_user(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Extension(auth): Extension<AuthenticatedUser>,
) -> Result<StatusCode, AppError> {
    if auth.role != "admin" {
        return Err(AppError(anyhow::anyhow!(DomainError::Forbidden(
            "Only admins can delete users".to_string()
        ))));
    }

    state.user_handler.delete_use_case.execute(&id).await?;
    Ok(StatusCode::NO_CONTENT)
}
