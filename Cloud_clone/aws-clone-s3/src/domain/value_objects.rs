#![allow(dead_code)]

use serde::{Deserialize, Serialize};
use std::fmt;

use super::errors::S3Error;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BucketName(String);

impl BucketName {
    pub fn new(name: &str) -> Result<Self, S3Error> {
        let name = name.trim().to_lowercase();

        if name.is_empty() {
            return Err(S3Error::ValidationError(
                "Bucket name cannot be empty".to_string(),
            ));
        }

        if name.len() < 3 || name.len() > 63 {
            return Err(S3Error::ValidationError(
                "Bucket name must be between 3 and 63 characters".to_string(),
            ));
        }

        if !name
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
        {
            return Err(S3Error::ValidationError(
                "Bucket name must contain only lowercase letters, digits, and hyphens".to_string(),
            ));
        }

        if name.starts_with('-') || name.ends_with('-') {
            return Err(S3Error::ValidationError(
                "Bucket name must not start or end with a hyphen".to_string(),
            ));
        }

        Ok(Self(name))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }

    pub fn into_inner(self) -> String {
        self.0
    }
}

impl fmt::Display for BucketName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ObjectKey(String);

impl ObjectKey {
    pub fn new(key: &str) -> Result<Self, S3Error> {
        let key = key.trim().to_string();

        if key.is_empty() {
            return Err(S3Error::ValidationError(
                "Object key cannot be empty".to_string(),
            ));
        }

        if key.len() > 1024 {
            return Err(S3Error::ValidationError(
                "Object key must be at most 1024 characters".to_string(),
            ));
        }

        Ok(Self(key))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }

    pub fn into_inner(self) -> String {
        self.0
    }
}

impl fmt::Display for ObjectKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ContentType(String);

impl ContentType {
    pub fn new(content_type: &str) -> Self {
        Self(content_type.to_string())
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }

    pub fn into_inner(self) -> String {
        self.0
    }
}

impl Default for ContentType {
    fn default() -> Self {
        Self("application/octet-stream".to_string())
    }
}

impl fmt::Display for ContentType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Size(usize);

impl Size {
    pub fn new(size: usize, max_size: usize) -> Result<Self, S3Error> {
        if size > max_size {
            return Err(S3Error::ObjectTooLarge {
                max: max_size,
                actual: size,
            });
        }
        Ok(Self(size))
    }

    pub fn as_usize(&self) -> usize {
        self.0
    }

    pub fn into_inner(self) -> usize {
        self.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_valid_bucket_name() {
        let name = BucketName::new("my-bucket").unwrap();
        assert_eq!(name.as_str(), "my-bucket");
    }

    #[test]
    fn test_valid_bucket_name_lowercased() {
        let name = BucketName::new("My-Bucket").unwrap();
        assert_eq!(name.as_str(), "my-bucket");
    }

    #[test]
    fn test_invalid_bucket_name_empty() {
        let result = BucketName::new("");
        assert!(result.is_err());
    }

    #[test]
    fn test_invalid_bucket_name_too_short() {
        let result = BucketName::new("ab");
        assert!(result.is_err());
    }

    #[test]
    fn test_invalid_bucket_name_with_uppercase() {
        let result = BucketName::new("MY-BUCKET");
        assert!(result.is_ok()); // Is lowercased
        assert_eq!(result.unwrap().as_str(), "my-bucket");
    }

    #[test]
    fn test_invalid_bucket_name_starts_with_hyphen() {
        let result = BucketName::new("-bucket");
        assert!(result.is_err());
    }

    #[test]
    fn test_valid_object_key() {
        let key = ObjectKey::new("images/foto.png").unwrap();
        assert_eq!(key.as_str(), "images/foto.png");
    }

    #[test]
    fn test_invalid_object_key_empty() {
        let result = ObjectKey::new("");
        assert!(result.is_err());
    }

    #[test]
    fn test_content_type_default() {
        let ct: ContentType = Default::default();
        assert_eq!(ct.as_str(), "application/octet-stream");
    }

    #[test]
    fn test_content_type_custom() {
        let ct = ContentType::new("image/png");
        assert_eq!(ct.as_str(), "image/png");
    }

    #[test]
    fn test_size_valid() {
        let size = Size::new(100, 400000).unwrap();
        assert_eq!(size.as_usize(), 100);
    }

    #[test]
    fn test_size_too_large() {
        let result = Size::new(500000, 400000);
        assert!(result.is_err());
    }
}
