mod application;
mod domain;
mod infrastructure;
mod presentation;

use anyhow::Context;
use aws_sdk_dynamodb::Client;
use std::net::SocketAddr;
use std::sync::Arc;
use tower_http::cors::CorsLayer;
use tower_http::trace::TraceLayer;
use tracing_subscriber::EnvFilter;

use crate::infrastructure::config::Config;
use crate::infrastructure::jwt::jwt_service::JwtService;
use crate::infrastructure::repositories::dynamodb_bucket_repo::DynamoDbBucketRepo;
use crate::infrastructure::repositories::dynamodb_object_repo::DynamoDbObjectRepo;
use crate::presentation::routes::create_router;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // Initialize tracing (JSON format for CloudWatch)
    tracing_subscriber::fmt()
        .json()
        .with_env_filter(EnvFilter::from_default_env())
        .init();

    tracing::info!("Starting aws-clone-s3 service");

    // Load configuration
    let config = Config::from_env().context("Failed to load configuration")?;
    tracing::info!(
        "Configuration loaded: port={}, dynamodb={}, max_object_size={}",
        config.port,
        config.dynamodb_endpoint,
        config.max_object_size
    );

    // Configure DynamoDB client
    let aws_config = aws_config::defaults(aws_config::BehaviorVersion::latest())
        .endpoint_url(&config.dynamodb_endpoint)
        .load()
        .await;

    let dynamodb_client = Client::new(&aws_config);

    // Initialize repositories
    let bucket_repo = Arc::new(DynamoDbBucketRepo::new(dynamodb_client.clone()))
        as Arc<dyn crate::application::ports::bucket_repository::BucketRepository>;

    let object_repo = Arc::new(DynamoDbObjectRepo::new(dynamodb_client))
        as Arc<dyn crate::application::ports::object_repository::ObjectRepository>;

    // Initialize JWT service (validation only)
    let jwt_service = JwtService::new(config.jwt_secret);

    // Build router
    let app = create_router(
        bucket_repo,
        object_repo,
        jwt_service,
        config.max_object_size,
    )
    .layer(TraceLayer::new_for_http())
    .layer(CorsLayer::permissive());

    // Start server
    let addr = SocketAddr::from(([0, 0, 0, 0], config.port));
    tracing::info!("Listening on {}", addr);

    let listener = tokio::net::TcpListener::bind(addr)
        .await
        .context("Failed to bind to address")?;

    axum::serve(listener, app).await.context("Server error")?;

    Ok(())
}
