use anyhow::{Context, Result};

#[derive(Debug, Clone)]
#[allow(dead_code)]
pub struct Config {
    pub port: u16,
    pub dynamodb_endpoint: String,
    pub dynamodb_region: String,
    pub jwt_secret: String,
    pub rust_log: String,
    pub max_object_size: usize,
}

impl Config {
    pub fn from_env() -> Result<Self> {
        Ok(Self {
            port: std::env::var("PORT")
                .unwrap_or_else(|_| "3006".to_string())
                .parse()
                .context("PORT must be a valid number")?,
            dynamodb_endpoint: std::env::var("DYNAMODB_ENDPOINT")
                .unwrap_or_else(|_| "http://localhost:8000".to_string()),
            dynamodb_region: std::env::var("DYNAMODB_REGION")
                .unwrap_or_else(|_| "us-east-1".to_string()),
            jwt_secret: std::env::var("JWT_SECRET")
                .unwrap_or_else(|_| "aws-clone-dev-secret".to_string()),
            rust_log: std::env::var("RUST_LOG").unwrap_or_else(|_| "info".to_string()),
            max_object_size: std::env::var("MAX_OBJECT_SIZE")
                .unwrap_or_else(|_| "409600".to_string())
                .parse()
                .context("MAX_OBJECT_SIZE must be a valid number")?,
        })
    }
}
