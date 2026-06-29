use std::sync::Arc;

use crate::application::ports::bucket_repository::BucketRepository;
use crate::domain::entities::Bucket;
use crate::domain::errors::S3Error;
use crate::domain::value_objects::BucketName;

#[derive(Clone)]
pub struct CreateBucketUseCase {
    bucket_repository: Arc<dyn BucketRepository>,
}

impl CreateBucketUseCase {
    pub fn new(bucket_repository: Arc<dyn BucketRepository>) -> Self {
        Self { bucket_repository }
    }

    pub async fn execute(
        &self,
        name: &str,
        owner_id: &str,
        owner_email: &str,
    ) -> Result<Bucket, S3Error> {
        let bucket_name = BucketName::new(name)?;

        // Check if bucket already exists
        if self.bucket_repository.exists(bucket_name.as_str()).await? {
            return Err(S3Error::BucketAlreadyExists(name.to_string()));
        }

        let bucket = Bucket::new(bucket_name, owner_id.to_string(), owner_email.to_string());
        self.bucket_repository.create(&bucket).await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use async_trait::async_trait;
    use std::sync::Arc;

    struct MockBucketRepo {
        buckets: Vec<Bucket>,
    }

    #[async_trait]
    impl BucketRepository for MockBucketRepo {
        async fn create(&self, bucket: &Bucket) -> Result<Bucket, S3Error> {
            Ok(bucket.clone())
        }
        async fn find_by_name(&self, _name: &str) -> Result<Bucket, S3Error> {
            Err(S3Error::BucketNotFound("not found".to_string()))
        }
        async fn find_by_owner(&self, _owner_id: &str) -> Result<Vec<Bucket>, S3Error> {
            Ok(self.buckets.clone())
        }
        async fn update(&self, _bucket: &Bucket) -> Result<Bucket, S3Error> {
            Err(S3Error::BucketNotFound("not found".to_string()))
        }
        async fn delete(&self, _name: &str) -> Result<(), S3Error> {
            Ok(())
        }
        async fn exists(&self, name: &str) -> Result<bool, S3Error> {
            Ok(self.buckets.iter().any(|b| b.name == name))
        }
    }

    #[tokio::test]
    async fn test_create_bucket_success() {
        let repo = MockBucketRepo { buckets: vec![] };
        let use_case = CreateBucketUseCase::new(Arc::new(repo));

        let result = use_case
            .execute("my-bucket", "user-1", "user@example.com")
            .await;
        assert!(result.is_ok());
        assert_eq!(result.unwrap().name, "my-bucket");
    }

    #[tokio::test]
    async fn test_create_bucket_already_exists() {
        let bucket = Bucket {
            name: "my-bucket".to_string(),
            owner_id: "user-1".to_string(),
            owner_email: "user@example.com".to_string(),
            created_at: "".to_string(),
            updated_at: "".to_string(),
            object_count: 0,
        };
        let repo = MockBucketRepo {
            buckets: vec![bucket],
        };
        let use_case = CreateBucketUseCase::new(Arc::new(repo));

        let result = use_case
            .execute("my-bucket", "user-1", "user@example.com")
            .await;
        assert!(result.is_err());
        assert!(matches!(
            result.unwrap_err(),
            S3Error::BucketAlreadyExists(_)
        ));
    }

    #[tokio::test]
    async fn test_create_bucket_invalid_name() {
        let repo = MockBucketRepo { buckets: vec![] };
        let use_case = CreateBucketUseCase::new(Arc::new(repo));

        let result = use_case.execute("ab", "user-1", "user@example.com").await;
        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), S3Error::ValidationError(_)));
    }
}
