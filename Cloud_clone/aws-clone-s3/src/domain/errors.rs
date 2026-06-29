use thiserror::Error;

#[derive(Error, Debug, Clone, PartialEq)]
pub enum S3Error {
    #[error("Bucket not found: {0}")]
    BucketNotFound(String),

    #[error("Bucket already exists: {0}")]
    BucketAlreadyExists(String),

    #[error("Object not found: {0}")]
    ObjectNotFound(String),

    #[error("Bucket not empty: {0}")]
    BucketNotEmpty(String),

    #[error("Validation error: {0}")]
    ValidationError(String),

    #[error("Unauthorized: {0}")]
    Unauthorized(String),

    #[error("Forbidden: {0}")]
    Forbidden(String),

    #[error("Object too large: max size is {max} bytes, got {actual} bytes")]
    ObjectTooLarge { max: usize, actual: usize },
}
