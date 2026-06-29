use anyhow::{Context, Result};

#[derive(Debug, Clone)]
pub struct Config {
    pub port: u16,
    pub dynamodb_endpoint: String,
    pub dynamodb_region: String,
    pub jwt_secret: String,
    pub jwt_expiration_secs: u64,
    pub refresh_expiration_secs: u64,
    pub rust_log: String,
}

impl Config {
    pub fn from_env() -> Result<Self> {
        Ok(Self {
            port: std::env::var("PORT")
                .unwrap_or_else(|_| "3001".to_string())
                .parse()
                .context("PORT must be a valid number")?,
            dynamodb_endpoint: std::env::var("DYNAMODB_ENDPOINT")
                .unwrap_or_else(|_| "http://localhost:8000".to_string()),
            dynamodb_region: std::env::var("DYNAMODB_REGION")
                .unwrap_or_else(|_| "us-east-1".to_string()),
            jwt_secret: std::env::var("JWT_SECRET")
                .unwrap_or_else(|_| "aws-clone-dev-secret".to_string()),
            jwt_expiration_secs: std::env::var("JWT_EXPIRATION_SECS")
                .unwrap_or_else(|_| "900".to_string())
                .parse()
                .context("JWT_EXPIRATION_SECS must be a valid number")?,
            refresh_expiration_secs: std::env::var("REFRESH_EXPIRATION_SECS")
                .unwrap_or_else(|_| "604800".to_string())
                .parse()
                .context("REFRESH_EXPIRATION_SECS must be a valid number")?,
            rust_log: std::env::var("RUST_LOG").unwrap_or_else(|_| "info".to_string()),
        })
    }
}
