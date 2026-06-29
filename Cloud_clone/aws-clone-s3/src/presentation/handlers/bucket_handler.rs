use axum::extract::{Extension, Path, State};
use axum::http::StatusCode;
use axum::Json;

use crate::application::use_cases::create_bucket::CreateBucketUseCase;
use crate::application::use_cases::delete_bucket::DeleteBucketUseCase;
use crate::application::use_cases::get_bucket::GetBucketUseCase;
use crate::application::use_cases::list_buckets::ListBucketsUseCase;
use crate::presentation::dtos::bucket_dtos::{
    BucketListResponse, BucketResponse, CreateBucketRequest,
};
use crate::presentation::errors::AppError;
use crate::presentation::middleware::auth_middleware::AuthenticatedUser;
use crate::presentation::routes::AppState;

#[derive(Clone)]
pub struct BucketHandler {
    pub create_use_case: CreateBucketUseCase,
    pub list_use_case: ListBucketsUseCase,
    pub get_use_case: GetBucketUseCase,
    pub delete_use_case: DeleteBucketUseCase,
}

impl BucketHandler {
    pub fn new(
        create_use_case: CreateBucketUseCase,
        list_use_case: ListBucketsUseCase,
        get_use_case: GetBucketUseCase,
        delete_use_case: DeleteBucketUseCase,
    ) -> Self {
        Self {
            create_use_case,
            list_use_case,
            get_use_case,
            delete_use_case,
        }
    }
}

/// POST /api/v1/s3/buckets
#[utoipa::path(
    post,
    path = "/api/v1/s3/buckets",
    request_body = CreateBucketRequest,
    responses(
        (status = 201, description = "Bucket created", body = BucketResponse),
        (status = 400, description = "Validation error"),
        (status = 409, description = "Bucket already exists"),
    ),
    tag = "buckets",
)]
pub async fn create_bucket(
    State(state): State<AppState>,
    Extension(auth): Extension<AuthenticatedUser>,
    Json(payload): Json<CreateBucketRequest>,
) -> Result<(StatusCode, Json<BucketResponse>), AppError> {
    let bucket = state
        .bucket_handler
        .create_use_case
        .execute(&payload.name, &auth.user_id, &auth.email)
        .await?;

    Ok((StatusCode::CREATED, Json(BucketResponse::from(bucket))))
}

/// GET /api/v1/s3/buckets
#[utoipa::path(
    get,
    path = "/api/v1/s3/buckets",
    responses(
        (status = 200, description = "List of buckets", body = BucketListResponse),
    ),
    tag = "buckets",
)]
pub async fn list_buckets(
    State(state): State<AppState>,
    Extension(auth): Extension<AuthenticatedUser>,
) -> Result<Json<BucketListResponse>, AppError> {
    let buckets = state
        .bucket_handler
        .list_use_case
        .execute(&auth.user_id)
        .await?;

    let bucket_responses: Vec<BucketResponse> =
        buckets.into_iter().map(BucketResponse::from).collect();
    let total = bucket_responses.len() as u64;

    Ok(Json(BucketListResponse {
        buckets: bucket_responses,
        total,
    }))
}

/// GET /api/v1/s3/buckets/{name}
#[utoipa::path(
    get,
    path = "/api/v1/s3/buckets/{name}",
    params(
        ("name" = String, Path, description = "Bucket name"),
    ),
    responses(
        (status = 200, description = "Bucket details", body = BucketResponse),
        (status = 404, description = "Bucket not found"),
    ),
    tag = "buckets",
)]
pub async fn get_bucket(
    State(state): State<AppState>,
    Path(name): Path<String>,
    Extension(_auth): Extension<AuthenticatedUser>,
) -> Result<Json<BucketResponse>, AppError> {
    let bucket = state.bucket_handler.get_use_case.execute(&name).await?;
    Ok(Json(BucketResponse::from(bucket)))
}

/// DELETE /api/v1/s3/buckets/{name}
#[utoipa::path(
    delete,
    path = "/api/v1/s3/buckets/{name}",
    params(
        ("name" = String, Path, description = "Bucket name"),
    ),
    responses(
        (status = 204, description = "Bucket deleted"),
        (status = 404, description = "Bucket not found"),
        (status = 409, description = "Bucket not empty"),
    ),
    tag = "buckets",
)]
pub async fn delete_bucket(
    State(state): State<AppState>,
    Path(name): Path<String>,
    Extension(auth): Extension<AuthenticatedUser>,
) -> Result<StatusCode, AppError> {
    state
        .bucket_handler
        .delete_use_case
        .execute(&name, &auth.user_id)
        .await?;

    Ok(StatusCode::NO_CONTENT)
}
