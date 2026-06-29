#![allow(dead_code)]

use chrono::Utc;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::value_objects::{BucketName, ContentType, ObjectKey};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Bucket {
    pub name: String,
    pub owner_id: String,
    pub owner_email: String,
    pub created_at: String,
    pub updated_at: String,
    pub object_count: u64,
}

impl Bucket {
    pub fn new(name: BucketName, owner_id: String, owner_email: String) -> Self {
        let now = Utc::now().to_rfc3339();
        Self {
            name: name.into_inner(),
            owner_id,
            owner_email,
            created_at: now.clone(),
            updated_at: now,
            object_count: 0,
        }
    }

    pub fn increment_object_count(&mut self) {
        self.object_count += 1;
        self.updated_at = Utc::now().to_rfc3339();
    }

    pub fn decrement_object_count(&mut self) {
        self.object_count = self.object_count.saturating_sub(1);
        self.updated_at = Utc::now().to_rfc3339();
    }

    pub fn is_empty(&self) -> bool {
        self.object_count == 0
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Object {
    pub id: String,
    pub key: String,
    pub bucket_name: String,
    pub content_type: String,
    pub content_length: u64,
    pub etag: String,
    pub last_modified: String,
    pub owner_id: String,
    pub body: String, // base64 encoded
}

impl Object {
    pub fn new(
        key: ObjectKey,
        bucket_name: String,
        content_type: ContentType,
        body: String,
        owner_id: String,
        etag: String,
    ) -> Self {
        let content_length = base64_decode_len(&body) as u64;
        Self {
            id: Uuid::new_v4().to_string(),
            key: key.into_inner(),
            bucket_name,
            content_type: content_type.into_inner(),
            content_length,
            etag,
            last_modified: Utc::now().to_rfc3339(),
            owner_id,
            body,
        }
    }
}

fn base64_decode_len(encoded: &str) -> usize {
    use base64::Engine;
    base64::engine::general_purpose::STANDARD
        .decode(encoded)
        .map(|v| v.len())
        .unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::value_objects::BucketName;
    use base64::Engine;
    use sha2::Digest;

    #[test]
    fn test_bucket_new() {
        let name = BucketName::new("my-bucket").unwrap();
        let bucket = Bucket::new(name, "user-1".to_string(), "user@example.com".to_string());

        assert_eq!(bucket.name, "my-bucket");
        assert_eq!(bucket.owner_id, "user-1");
        assert_eq!(bucket.owner_email, "user@example.com");
        assert_eq!(bucket.object_count, 0);
        assert!(bucket.is_empty());
    }

    #[test]
    fn test_bucket_increment_decrement() {
        let name = BucketName::new("my-bucket").unwrap();
        let mut bucket = Bucket::new(name, "user-1".to_string(), "user@example.com".to_string());

        bucket.increment_object_count();
        assert_eq!(bucket.object_count, 1);
        assert!(!bucket.is_empty());

        bucket.decrement_object_count();
        assert_eq!(bucket.object_count, 0);
        assert!(bucket.is_empty());
    }

    #[test]
    fn test_object_new() {
        let key = ObjectKey::new("test.txt").unwrap();
        let ct = ContentType::new("text/plain");
        let body = "Hello, World!";
        let encoded = base64::engine::general_purpose::STANDARD.encode(body);
        let etag = hex::encode(sha2::Sha256::digest(body.as_bytes()));

        let obj = Object::new(
            key,
            "my-bucket".to_string(),
            ct,
            encoded.clone(),
            "user-1".to_string(),
            etag.clone(),
        );

        assert_eq!(obj.key, "test.txt");
        assert_eq!(obj.bucket_name, "my-bucket");
        assert_eq!(obj.content_type, "text/plain");
        assert_eq!(obj.content_length, 13);
        assert_eq!(obj.owner_id, "user-1");
        assert_eq!(obj.body, encoded);
        assert_eq!(obj.etag, etag);
    }
}
