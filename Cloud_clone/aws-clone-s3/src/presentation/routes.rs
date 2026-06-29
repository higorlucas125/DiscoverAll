use axum::middleware;
use axum::routing::{delete, get, head, put};
use axum::{routing::post, Router};
use std::sync::Arc;

use crate::application::ports::bucket_repository::BucketRepository;
use crate::application::ports::object_repository::ObjectRepository;
use crate::application::use_cases::create_bucket::CreateBucketUseCase;
use crate::application::use_cases::delete_bucket::DeleteBucketUseCase;
use crate::application::use_cases::delete_object::DeleteObjectUseCase;
use crate::application::use_cases::get_bucket::GetBucketUseCase;
use crate::application::use_cases::get_object::GetObjectUseCase;
use crate::application::use_cases::head_object::HeadObjectUseCase;
use crate::application::use_cases::list_buckets::ListBucketsUseCase;
use crate::application::use_cases::list_objects::ListObjectsUseCase;
use crate::application::use_cases::put_object::PutObjectUseCase;
use crate::infrastructure::jwt::jwt_service::JwtService;
use crate::presentation::handlers::bucket_handler::{self, BucketHandler};
use crate::presentation::handlers::object_handler::{self, ObjectHandler};
use crate::presentation::middleware::auth_middleware;
use crate::presentation::openapi::ApiDoc;
use tower_http::add_extension::AddExtensionLayer;
use utoipa::OpenApi;
use utoipa_swagger_ui::SwaggerUi;

/// Shared application state
#[derive(Clone)]
pub struct AppState {
    pub bucket_handler: BucketHandler,
    pub object_handler: ObjectHandler,
}

pub fn create_router(
    bucket_repo: Arc<dyn BucketRepository>,
    object_repo: Arc<dyn ObjectRepository>,
    jwt_service: JwtService,
    max_object_size: usize,
) -> Router {
    let jwt_service = Arc::new(jwt_service);

    // Create use cases
    let create_bucket_use_case = CreateBucketUseCase::new(bucket_repo.clone());
    let list_buckets_use_case = ListBucketsUseCase::new(bucket_repo.clone());
    let get_bucket_use_case = GetBucketUseCase::new(bucket_repo.clone());
    let delete_bucket_use_case = DeleteBucketUseCase::new(bucket_repo.clone(), object_repo.clone());

    let put_object_use_case =
        PutObjectUseCase::new(bucket_repo.clone(), object_repo.clone(), max_object_size);
    let get_object_use_case = GetObjectUseCase::new(object_repo.clone());
    let list_objects_use_case = ListObjectsUseCase::new(object_repo.clone());
    let delete_object_use_case = DeleteObjectUseCase::new(bucket_repo.clone(), object_repo.clone());
    let head_object_use_case = HeadObjectUseCase::new(object_repo.clone());

    // Create handlers
    let bucket_handler = BucketHandler::new(
        create_bucket_use_case,
        list_buckets_use_case,
        get_bucket_use_case,
        delete_bucket_use_case,
    );

    let object_handler = ObjectHandler::new(
        put_object_use_case,
        get_object_use_case,
        list_objects_use_case,
        delete_object_use_case,
        head_object_use_case,
    );

    let state = AppState {
        bucket_handler,
        object_handler,
    };

    // Public routes (no auth required)
    let public_routes = Router::new().route("/api/v1/s3/health", get(health_check));

    // Protected routes (auth required)
    let bucket_routes = Router::new()
        .route("/api/v1/s3/buckets", post(bucket_handler::create_bucket))
        .route("/api/v1/s3/buckets", get(bucket_handler::list_buckets))
        .route("/api/v1/s3/buckets/:name", get(bucket_handler::get_bucket))
        .route(
            "/api/v1/s3/buckets/:name",
            delete(bucket_handler::delete_bucket),
        );

    let object_routes = Router::new()
        .route(
            "/api/v1/s3/buckets/:name/objects/:key",
            put(object_handler::put_object),
        )
        .route(
            "/api/v1/s3/buckets/:name/objects/:key",
            get(object_handler::get_object),
        )
        .route(
            "/api/v1/s3/buckets/:name/objects/:key",
            head(object_handler::head_object),
        )
        .route(
            "/api/v1/s3/buckets/:name/objects/:key",
            delete(object_handler::delete_object),
        )
        .route(
            "/api/v1/s3/buckets/:name/objects",
            get(object_handler::list_objects),
        );

    let protected_routes = Router::new()
        .merge(bucket_routes)
        .merge(object_routes)
        .layer(middleware::from_fn(auth_middleware::auth_middleware))
        .layer(AddExtensionLayer::new(jwt_service));

    // Swagger UI
    let swagger = Router::new().merge(
        SwaggerUi::new("/api/v1/s3/swagger")
            .url("/api/v1/s3/api-docs/openapi.json", ApiDoc::openapi()),
    );

    // Combine all routes and attach state
    Router::new()
        .merge(public_routes)
        .merge(protected_routes)
        .merge(swagger)
        .with_state(state)
}

/// GET /api/v1/s3/health
#[utoipa::path(
    get,
    path = "/api/v1/s3/health",
    responses(
        (status = 200, description = "Service is healthy"),
    ),
    tag = "health",
)]
pub async fn health_check() -> axum::response::Json<serde_json::Value> {
    axum::Json(serde_json::json!({
        "status": "ok",
        "service": "aws-clone-s3",
        "version": env!("CARGO_PKG_VERSION"),
    }))
}
