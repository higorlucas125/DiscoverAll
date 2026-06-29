use axum::extract::{Extension, Path, Query, State};
use axum::http::StatusCode;
use axum::Json;
use base64::Engine;
use serde::Deserialize;
use utoipa::IntoParams;

use crate::application::use_cases::delete_object::DeleteObjectUseCase;
use crate::application::use_cases::get_object::GetObjectUseCase;
use crate::application::use_cases::head_object::HeadObjectUseCase;
use crate::application::use_cases::list_objects::ListObjectsUseCase;
use crate::application::use_cases::put_object::PutObjectUseCase;
use crate::presentation::dtos::object_dtos::{
    ObjectListResponse, ObjectResponse, ObjectSummary, PutObjectRequest,
};
use crate::presentation::errors::AppError;
use crate::presentation::middleware::auth_middleware::AuthenticatedUser;
use crate::presentation::routes::AppState;

#[derive(Clone)]
pub struct ObjectHandler {
    pub put_use_case: PutObjectUseCase,
    pub get_use_case: GetObjectUseCase,
    pub list_use_case: ListObjectsUseCase,
    pub delete_use_case: DeleteObjectUseCase,
    pub head_use_case: HeadObjectUseCase,
}

impl ObjectHandler {
    pub fn new(
        put_use_case: PutObjectUseCase,
        get_use_case: GetObjectUseCase,
        list_use_case: ListObjectsUseCase,
        delete_use_case: DeleteObjectUseCase,
        head_use_case: HeadObjectUseCase,
    ) -> Self {
        Self {
            put_use_case,
            get_use_case,
            list_use_case,
            delete_use_case,
            head_use_case,
        }
    }
}

#[derive(Debug, Deserialize, IntoParams)]
pub struct ListObjectsParams {
    pub prefix: Option<String>,
}

/// PUT /api/v1/s3/buckets/{name}/objects/{key}
#[utoipa::path(
    put,
    path = "/api/v1/s3/buckets/{name}/objects/{key}",
    params(
        ("name" = String, Path, description = "Bucket name"),
        ("key" = String, Path, description = "Object key"),
    ),
    request_body = PutObjectRequest,
    responses(
        (status = 201, description = "Object created", body = ObjectResponse),
        (status = 400, description = "Validation error"),
        (status = 404, description = "Bucket not found"),
    ),
    tag = "objects",
)]
pub async fn put_object(
    State(state): State<AppState>,
    Path((bucket_name, key)): Path<(String, String)>,
    Extension(auth): Extension<AuthenticatedUser>,
    Json(payload): Json<PutObjectRequest>,
) -> Result<(StatusCode, Json<ObjectResponse>), AppError> {
    let body = base64::engine::general_purpose::STANDARD
        .decode(&payload.body)
        .map_err(|e| {
            AppError(anyhow::anyhow!(
                crate::domain::errors::S3Error::ValidationError(format!(
                    "Invalid base64 body: {}",
                    e
                ))
            ))
        })?;

    let object = state
        .object_handler
        .put_use_case
        .execute(
            &bucket_name,
            &key,
            payload.content_type.as_deref(),
            &body,
            &auth.user_id,
        )
        .await?;

    Ok((StatusCode::CREATED, Json(ObjectResponse::from(object))))
}

/// GET /api/v1/s3/buckets/{name}/objects/{key}
#[utoipa::path(
    get,
    path = "/api/v1/s3/buckets/{name}/objects/{key}",
    params(
        ("name" = String, Path, description = "Bucket name"),
        ("key" = String, Path, description = "Object key"),
    ),
    responses(
        (status = 200, description = "Object content", body = ObjectResponse),
        (status = 404, description = "Object not found"),
    ),
    tag = "objects",
)]
pub async fn get_object(
    State(state): State<AppState>,
    Path((bucket_name, key)): Path<(String, String)>,
    Extension(_auth): Extension<AuthenticatedUser>,
) -> Result<Json<ObjectResponse>, AppError> {
    let object = state
        .object_handler
        .get_use_case
        .execute(&bucket_name, &key)
        .await?;

    Ok(Json(ObjectResponse::from(object)))
}

/// GET /api/v1/s3/buckets/{name}/objects
#[utoipa::path(
    get,
    path = "/api/v1/s3/buckets/{name}/objects",
    params(
        ("name" = String, Path, description = "Bucket name"),
        ("prefix" = Option<String>, Query, description = "Prefix filter"),
    ),
    responses(
        (status = 200, description = "List of objects", body = ObjectListResponse),
        (status = 404, description = "Bucket not found"),
    ),
    tag = "objects",
)]
pub async fn list_objects(
    State(state): State<AppState>,
    Path(bucket_name): Path<String>,
    Query(params): Query<ListObjectsParams>,
    Extension(_auth): Extension<AuthenticatedUser>,
) -> Result<Json<ObjectListResponse>, AppError> {
    let result = state
        .object_handler
        .list_use_case
        .execute(&bucket_name, params.prefix.as_deref())
        .await?;

    let objects: Vec<ObjectSummary> = result
        .objects
        .into_iter()
        .map(ObjectSummary::from)
        .collect();
    let total = objects.len() as u64;

    Ok(Json(ObjectListResponse {
        objects,
        prefix: result.prefix,
        total,
    }))
}

/// DELETE /api/v1/s3/buckets/{name}/objects/{key}
#[utoipa::path(
    delete,
    path = "/api/v1/s3/buckets/{name}/objects/{key}",
    params(
        ("name" = String, Path, description = "Bucket name"),
        ("key" = String, Path, description = "Object key"),
    ),
    responses(
        (status = 204, description = "Object deleted"),
        (status = 404, description = "Object not found"),
    ),
    tag = "objects",
)]
pub async fn delete_object(
    State(state): State<AppState>,
    Path((bucket_name, key)): Path<(String, String)>,
    Extension(auth): Extension<AuthenticatedUser>,
) -> Result<StatusCode, AppError> {
    state
        .object_handler
        .delete_use_case
        .execute(&bucket_name, &key, &auth.user_id)
        .await?;

    Ok(StatusCode::NO_CONTENT)
}

/// HEAD /api/v1/s3/buckets/{name}/objects/{key}
#[utoipa::path(
    head,
    path = "/api/v1/s3/buckets/{name}/objects/{key}",
    params(
        ("name" = String, Path, description = "Bucket name"),
        ("key" = String, Path, description = "Object key"),
    ),
    responses(
        (status = 200, description = "Object metadata (no body)"),
        (status = 404, description = "Object not found"),
    ),
    tag = "objects",
)]
pub async fn head_object(
    State(state): State<AppState>,
    Path((bucket_name, key)): Path<(String, String)>,
    Extension(_auth): Extension<AuthenticatedUser>,
) -> Result<Json<ObjectResponse>, AppError> {
    let object = state
        .object_handler
        .head_use_case
        .execute(&bucket_name, &key)
        .await?;

    // Return metadata without body for HEAD requests
    Ok(Json(ObjectResponse {
        body: None,
        ..ObjectResponse::from(object)
    }))
}
