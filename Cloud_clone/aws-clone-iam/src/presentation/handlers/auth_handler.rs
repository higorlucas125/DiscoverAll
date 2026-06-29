use axum::extract::{Extension, State};
use axum::http::StatusCode;
use axum::Json;
use validator::Validate;

use crate::application::use_cases::login_user::LoginUserUseCase;
use crate::application::use_cases::refresh_token::RefreshTokenUseCase;
use crate::application::use_cases::register_user::RegisterUserUseCase;
use crate::infrastructure::jwt::jwt_service::JwtService;
use crate::presentation::dtos::auth_dtos::{
    AuthMeResponse, LoginRequest, RefreshTokenRequest, RegisterRequest, TokenResponse,
};
use crate::presentation::errors::AppError;
use crate::presentation::middleware::auth_middleware::AuthenticatedUser;
use crate::presentation::routes::AppState;

#[derive(Clone)]
pub struct AuthHandler {
    pub register_use_case: RegisterUserUseCase,
    pub login_use_case: LoginUserUseCase,
    pub refresh_use_case: RefreshTokenUseCase,
    pub jwt_service: JwtService,
}

impl AuthHandler {
    pub fn new(
        register_use_case: RegisterUserUseCase,
        login_use_case: LoginUserUseCase,
        refresh_use_case: RefreshTokenUseCase,
        jwt_service: JwtService,
    ) -> Self {
        Self {
            register_use_case,
            login_use_case,
            refresh_use_case,
            jwt_service,
        }
    }
}

/// POST /api/v1/iam/auth/register
#[utoipa::path(
    post,
    path = "/api/v1/iam/auth/register",
    request_body = RegisterRequest,
    responses(
        (status = 201, description = "User registered successfully", body = TokenResponse),
        (status = 400, description = "Validation error"),
        (status = 409, description = "User already exists"),
    ),
    tag = "auth",
)]
pub async fn register(
    State(state): State<AppState>,
    Json(payload): Json<RegisterRequest>,
) -> Result<(StatusCode, Json<TokenResponse>), AppError> {
    payload.validate().map_err(|e| {
        AppError(anyhow::anyhow!(
            crate::domain::errors::DomainError::ValidationError(e.to_string())
        ))
    })?;

    let user = state
        .auth_handler
        .register_use_case
        .execute(&payload.name, &payload.email, &payload.password)
        .await?;

    let token_pair = state
        .auth_handler
        .jwt_service
        .generate_token_pair(&user.id, &user.email, &user.name, &user.role)
        .map_err(|e| AppError(anyhow::anyhow!(e)))?;

    let response = TokenResponse {
        access_token: token_pair.access_token.clone(),
        refresh_token: token_pair.refresh_token,
        expires_in: 900,
        token_type: "Bearer".to_string(),
        token: token_pair.access_token,
        user: AuthMeResponse::from(user),
    };

    Ok((StatusCode::CREATED, Json(response)))
}

/// POST /api/v1/iam/auth/login
#[utoipa::path(
    post,
    path = "/api/v1/iam/auth/login",
    request_body = LoginRequest,
    responses(
        (status = 200, description = "Login successful", body = TokenResponse),
        (status = 401, description = "Invalid credentials"),
    ),
    tag = "auth",
)]
pub async fn login(
    State(state): State<AppState>,
    Json(payload): Json<LoginRequest>,
) -> Result<Json<TokenResponse>, AppError> {
    payload.validate().map_err(|e| {
        AppError(anyhow::anyhow!(
            crate::domain::errors::DomainError::ValidationError(e.to_string())
        ))
    })?;

    let user = state
        .auth_handler
        .login_use_case
        .execute(&payload.email, &payload.password)
        .await?;

    let token_pair = state
        .auth_handler
        .jwt_service
        .generate_token_pair(&user.id, &user.email, &user.name, &user.role)
        .map_err(|e| AppError(anyhow::anyhow!(e)))?;

    let response = TokenResponse {
        access_token: token_pair.access_token.clone(),
        refresh_token: token_pair.refresh_token,
        expires_in: 900,
        token_type: "Bearer".to_string(),
        token: token_pair.access_token,
        user: AuthMeResponse::from(user),
    };

    Ok(Json(response))
}

/// GET /api/v1/iam/auth/me
#[utoipa::path(
    get,
    path = "/api/v1/iam/auth/me",
    responses(
        (status = 200, description = "Current user info", body = AuthMeResponse),
        (status = 401, description = "Unauthorized"),
    ),
    tag = "auth",
)]
pub async fn me(
    State(state): State<AppState>,
    Extension(auth): Extension<AuthenticatedUser>,
) -> Result<Json<AuthMeResponse>, AppError> {
    let user = state
        .auth_handler
        .refresh_use_case
        .execute(&auth.user_id)
        .await?;

    Ok(Json(AuthMeResponse::from(user)))
}

/// POST /api/v1/iam/auth/refresh
#[utoipa::path(
    post,
    path = "/api/v1/iam/auth/refresh",
    request_body = RefreshTokenRequest,
    responses(
        (status = 200, description = "Token refreshed", body = TokenResponse),
        (status = 401, description = "Invalid refresh token"),
    ),
    tag = "auth",
)]
pub async fn refresh(
    State(state): State<AppState>,
    Json(payload): Json<RefreshTokenRequest>,
) -> Result<Json<TokenResponse>, AppError> {
    let claims = state
        .auth_handler
        .jwt_service
        .validate_token(&payload.refresh_token)?;

    let user = state
        .auth_handler
        .refresh_use_case
        .execute(&claims.sub)
        .await?;

    let token_pair = state
        .auth_handler
        .jwt_service
        .generate_token_pair(&user.id, &user.email, &user.name, &user.role)
        .map_err(|e| AppError(anyhow::anyhow!(e)))?;

    let response = TokenResponse {
        access_token: token_pair.access_token.clone(),
        refresh_token: token_pair.refresh_token,
        expires_in: 900,
        token_type: "Bearer".to_string(),
        token: token_pair.access_token,
        user: AuthMeResponse::from(user),
    };

    Ok(Json(response))
}
