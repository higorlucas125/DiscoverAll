use utoipa::OpenApi;

#[derive(OpenApi)]
#[openapi(
    paths(
        crate::presentation::routes::health_check,
        crate::presentation::handlers::auth_handler::register,
        crate::presentation::handlers::auth_handler::login,
        crate::presentation::handlers::auth_handler::me,
        crate::presentation::handlers::auth_handler::refresh,
        crate::presentation::handlers::user_handler::list_users,
        crate::presentation::handlers::user_handler::get_user,
        crate::presentation::handlers::user_handler::update_user,
        crate::presentation::handlers::user_handler::delete_user,
    ),
    components(
        schemas(
            crate::presentation::dtos::auth_dtos::RegisterRequest,
            crate::presentation::dtos::auth_dtos::LoginRequest,
            crate::presentation::dtos::auth_dtos::TokenResponse,
            crate::presentation::dtos::auth_dtos::RefreshTokenRequest,
            crate::presentation::dtos::auth_dtos::AuthMeResponse,
            crate::presentation::dtos::user_dtos::UserResponse,
            crate::presentation::dtos::user_dtos::UserListResponse,
            crate::presentation::dtos::user_dtos::CreateUserRequest,
            crate::presentation::dtos::user_dtos::UpdateUserRequest,
        )
    ),
    tags(
        (name = "auth", description = "Authentication endpoints"),
        (name = "users", description = "User management endpoints"),
        (name = "health", description = "Health check endpoint"),
    ),
    info(
        title = "AWS Clone IAM API",
        description = "Mock IAM authentication service for AWS Clone ecosystem",
        version = "0.1.0",
    ),
    servers(
        (url = "/api/v1/iam", description = "IAM Service API"),
    ),
)]
pub struct ApiDoc;
