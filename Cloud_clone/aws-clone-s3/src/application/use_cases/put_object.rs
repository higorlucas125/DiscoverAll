use base64::Engine;
use std::sync::Arc;

use sha2::Digest;

use crate::application::ports::bucket_repository::BucketRepository;
use crate::application::ports::object_repository::ObjectRepository;
use crate::domain::entities::Object;
use crate::domain::errors::S3Error;
use crate::domain::value_objects::{ContentType, ObjectKey, Size};

#[derive(Clone)]
pub struct PutObjectUseCase {
    bucket_repository: Arc<dyn BucketRepository>,
    object_repository: Arc<dyn ObjectRepository>,
    max_object_size: usize,
}

impl PutObjectUseCase {
    pub fn new(
        bucket_repository: Arc<dyn BucketRepository>,
        object_repository: Arc<dyn ObjectRepository>,
        max_object_size: usize,
    ) -> Self {
        Self {
            bucket_repository,
            object_repository,
            max_object_size,
        }
    }

    pub async fn execute(
        &self,
        bucket_name: &str,
        key: &str,
        content_type: Option<&str>,
        body: &[u8],
        owner_id: &str,
    ) -> Result<Object, S3Error> {
        // Validate bucket exists
        let bucket = self.bucket_repository.find_by_name(bucket_name).await?;

        // Validate key
        let object_key = ObjectKey::new(key)?;

        // Validate size
        Size::new(body.len(), self.max_object_size)?;

        // Generate ETag (SHA256)
        let etag = hex::encode(sha2::Sha256::digest(body));

        // Encode body to base64
        let encoded_body = base64::engine::general_purpose::STANDARD.encode(body);

        // Content type
        let ct = match content_type {
            Some(ct) => ContentType::new(ct),
            None => ContentType::default(),
        };

        let object = Object::new(
            object_key,
            bucket_name.to_string(),
            ct,
            encoded_body,
            owner_id.to_string(),
            etag,
        );

        let saved = self.object_repository.put(&object).await?;

        // Update bucket object count
        let mut bucket = bucket;
        bucket.increment_object_count();
        self.bucket_repository.update(&bucket).await?;

        Ok(saved)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::application::ports::object_repository::ListObjectsResult;
    use async_trait::async_trait;
    use std::sync::Arc;

    struct MockBucketRepo {
        buckets: Vec<crate::domain::entities::Bucket>,
    }

    #[async_trait]
    impl BucketRepository for MockBucketRepo {
        async fn create(
            &self,
            _bucket: &crate::domain::entities::Bucket,
        ) -> Result<crate::domain::entities::Bucket, S3Error> {
            Ok(_bucket.clone())
        }
        async fn find_by_name(
            &self,
            name: &str,
        ) -> Result<crate::domain::entities::Bucket, S3Error> {
            self.buckets
                .iter()
                .find(|b| b.name == name)
                .cloned()
                .ok_or_else(|| S3Error::BucketNotFound(name.to_string()))
        }
        async fn find_by_owner(
            &self,
            _owner_id: &str,
        ) -> Result<Vec<crate::domain::entities::Bucket>, S3Error> {
            Ok(self.buckets.clone())
        }
        async fn update(
            &self,
            _bucket: &crate::domain::entities::Bucket,
        ) -> Result<crate::domain::entities::Bucket, S3Error> {
            Ok(_bucket.clone())
        }
        async fn delete(&self, _name: &str) -> Result<(), S3Error> {
            Ok(())
        }
        async fn exists(&self, _name: &str) -> Result<bool, S3Error> {
            Ok(false)
        }
    }

    struct MockObjectRepo {
        objects: std::sync::Mutex<Vec<Object>>,
    }

    impl MockObjectRepo {
        fn new() -> Self {
            Self {
                objects: std::sync::Mutex::new(vec![]),
            }
        }
    }

    #[async_trait]
    impl ObjectRepository for MockObjectRepo {
        async fn put(&self, object: &Object) -> Result<Object, S3Error> {
            let mut objs = self.objects.lock().unwrap();
            objs.push(object.clone());
            Ok(object.clone())
        }
        async fn get(&self, _bucket_name: &str, _key: &str) -> Result<Object, S3Error> {
            Err(S3Error::ObjectNotFound("not found".to_string()))
        }
        async fn list(
            &self,
            _bucket_name: &str,
            _prefix: Option<&str>,
        ) -> Result<ListObjectsResult, S3Error> {
            Ok(ListObjectsResult {
                objects: vec![],
                prefix: None,
            })
        }
        async fn delete(&self, _bucket_name: &str, _key: &str) -> Result<(), S3Error> {
            Ok(())
        }
        async fn head(&self, _bucket_name: &str, _key: &str) -> Result<Object, S3Error> {
            Err(S3Error::ObjectNotFound("not found".to_string()))
        }
        async fn count_by_bucket(&self, _bucket_name: &str) -> Result<u64, S3Error> {
            let objs = self.objects.lock().unwrap();
            Ok(objs.len() as u64)
        }
    }

    #[tokio::test]
    async fn test_put_object_success() {
        let bucket = crate::domain::entities::Bucket {
            name: "my-bucket".to_string(),
            owner_id: "user-1".to_string(),
            owner_email: "user@example.com".to_string(),
            created_at: "".to_string(),
            updated_at: "".to_string(),
            object_count: 0,
        };
        let bucket_repo = MockBucketRepo {
            buckets: vec![bucket],
        };
        let object_repo = MockObjectRepo::new();
        let use_case = PutObjectUseCase::new(Arc::new(bucket_repo), Arc::new(object_repo), 409600);

        let result = use_case
            .execute(
                "my-bucket",
                "test.txt",
                Some("text/plain"),
                b"Hello, World!",
                "user-1",
            )
            .await;
        assert!(result.is_ok());
        let obj = result.unwrap();
        assert_eq!(obj.key, "test.txt");
        assert_eq!(obj.content_type, "text/plain");
    }

    #[tokio::test]
    async fn test_put_object_bucket_not_found() {
        let bucket_repo = MockBucketRepo { buckets: vec![] };
        let object_repo = MockObjectRepo::new();
        let use_case = PutObjectUseCase::new(Arc::new(bucket_repo), Arc::new(object_repo), 409600);

        let result = use_case
            .execute("nonexistent", "test.txt", None, b"Hello!", "user-1")
            .await;
        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), S3Error::BucketNotFound(_)));
    }
}
