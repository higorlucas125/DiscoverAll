use utoipa::OpenApi;

#[derive(OpenApi)]
#[openapi(
    paths(
        crate::presentation::routes::health_check,
        crate::presentation::handlers::bucket_handler::create_bucket,
        crate::presentation::handlers::bucket_handler::list_buckets,
        crate::presentation::handlers::bucket_handler::get_bucket,
        crate::presentation::handlers::bucket_handler::delete_bucket,
        crate::presentation::handlers::object_handler::put_object,
        crate::presentation::handlers::object_handler::get_object,
        crate::presentation::handlers::object_handler::list_objects,
        crate::presentation::handlers::object_handler::delete_object,
        crate::presentation::handlers::object_handler::head_object,
    ),
    components(
        schemas(
            crate::presentation::dtos::bucket_dtos::CreateBucketRequest,
            crate::presentation::dtos::bucket_dtos::BucketResponse,
            crate::presentation::dtos::bucket_dtos::BucketListResponse,
            crate::presentation::dtos::object_dtos::PutObjectRequest,
            crate::presentation::dtos::object_dtos::ObjectResponse,
            crate::presentation::dtos::object_dtos::ObjectListResponse,
            crate::presentation::dtos::object_dtos::ObjectSummary,
        )
    ),
    tags(
        (name = "buckets", description = "Bucket management endpoints"),
        (name = "objects", description = "Object management endpoints"),
        (name = "health", description = "Health check endpoint"),
    ),
    info(
        title = "AWS Clone S3 API",
        description = "Mock S3 object storage service for AWS Clone ecosystem",
        version = "0.1.0",
    ),
    servers(
        (url = "/api/v1/s3", description = "S3 Service API"),
    ),
)]
pub struct ApiDoc;
