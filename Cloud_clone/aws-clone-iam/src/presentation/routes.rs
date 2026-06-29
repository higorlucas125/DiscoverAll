use axum::middleware;
use axum::routing::{delete, get, post, put};
use axum::Router;
use std::sync::Arc;

use crate::application::ports::user_repository::UserRepository;
use crate::application::use_cases::delete_user::DeleteUserUseCase;
use crate::application::use_cases::get_user::GetUserUseCase;
use crate::application::use_cases::list_users::ListUsersUseCase;
use crate::application::use_cases::login_user::LoginUserUseCase;
use crate::application::use_cases::refresh_token::RefreshTokenUseCase;
use crate::application::use_cases::register_user::RegisterUserUseCase;
use crate::application::use_cases::update_user::UpdateUserUseCase;
use crate::infrastructure::jwt::jwt_service::JwtService;
use crate::presentation::handlers::auth_handler::{self, AuthHandler};
use crate::presentation::handlers::user_handler::{self, UserHandler};
use crate::presentation::middleware::auth_middleware;
use crate::presentation::openapi::ApiDoc;
use tower_http::add_extension::AddExtensionLayer;
use utoipa::OpenApi;
use utoipa_swagger_ui::SwaggerUi;

/// Shared application state
#[derive(Clone)]
pub struct AppState {
    pub auth_handler: AuthHandler,
    pub user_handler: UserHandler,
}

pub fn create_router(user_repo: Arc<dyn UserRepository>, jwt_service: JwtService) -> Router {
    let jwt_service = Arc::new(jwt_service);

    // Create use cases
    let register_use_case = RegisterUserUseCase::new(user_repo.clone());
    let login_use_case = LoginUserUseCase::new(user_repo.clone());
    let get_use_case = GetUserUseCase::new(user_repo.clone());
    let list_use_case = ListUsersUseCase::new(user_repo.clone());
    let update_use_case = UpdateUserUseCase::new(user_repo.clone());
    let delete_use_case = DeleteUserUseCase::new(user_repo.clone());
    let refresh_use_case = RefreshTokenUseCase::new(user_repo);

    // Create handlers
    let auth_handler = AuthHandler::new(
        register_use_case,
        login_use_case,
        refresh_use_case,
        (*jwt_service).clone(),
    );

    let user_handler = UserHandler::new(
        get_use_case,
        list_use_case,
        update_use_case,
        delete_use_case,
    );

    let state = AppState {
        auth_handler,
        user_handler,
    };

    // Public routes (no auth required)
    let public_routes = Router::new()
        .route("/api/v1/iam/health", get(health_check))
        .route("/api/v1/iam/auth/register", post(auth_handler::register))
        .route("/api/v1/iam/auth/login", post(auth_handler::login));

    // Protected routes (auth required)
    let protected_routes = Router::new()
        .route("/api/v1/iam/auth/me", get(auth_handler::me))
        .route("/api/v1/iam/auth/refresh", post(auth_handler::refresh))
        .route("/api/v1/iam/users", get(user_handler::list_users))
        .route("/api/v1/iam/users/:id", get(user_handler::get_user))
        .route("/api/v1/iam/users/:id", put(user_handler::update_user))
        .route("/api/v1/iam/users/:id", delete(user_handler::delete_user))
        .layer(middleware::from_fn(auth_middleware::auth_middleware))
        .layer(AddExtensionLayer::new(jwt_service));

    // Swagger UI
    let swagger = Router::new().merge(
        SwaggerUi::new("/api/v1/iam/swagger")
            .url("/api/v1/iam/api-docs/openapi.json", ApiDoc::openapi()),
    );

    // Combine all routes and attach state
    Router::new()
        .merge(public_routes)
        .merge(protected_routes)
        .merge(swagger)
        .with_state(state)
}

/// GET /api/v1/iam/health
#[utoipa::path(
    get,
    path = "/api/v1/iam/health",
    responses(
        (status = 200, description = "Service is healthy"),
    ),
    tag = "health",
)]
pub async fn health_check() -> axum::response::Json<serde_json::Value> {
    axum::Json(serde_json::json!({
        "status": "ok",
        "service": "aws-clone-iam",
        "version": env!("CARGO_PKG_VERSION"),
    }))
}
