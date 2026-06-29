use std::sync::Arc;

use crate::application::ports::bucket_repository::BucketRepository;
use crate::domain::entities::Bucket;
use crate::domain::errors::S3Error;

#[derive(Clone)]
pub struct ListBucketsUseCase {
    bucket_repository: Arc<dyn BucketRepository>,
}

impl ListBucketsUseCase {
    pub fn new(bucket_repository: Arc<dyn BucketRepository>) -> Self {
        Self { bucket_repository }
    }

    pub async fn execute(&self, owner_id: &str) -> Result<Vec<Bucket>, S3Error> {
        self.bucket_repository.find_by_owner(owner_id).await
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
        async fn create(&self, _bucket: &Bucket) -> Result<Bucket, S3Error> {
            Ok(_bucket.clone())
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
        async fn exists(&self, _name: &str) -> Result<bool, S3Error> {
            Ok(false)
        }
    }

    #[tokio::test]
    async fn test_list_buckets() {
        let buckets = vec![Bucket {
            name: "bucket-1".to_string(),
            owner_id: "user-1".to_string(),
            owner_email: "user@example.com".to_string(),
            created_at: "".to_string(),
            updated_at: "".to_string(),
            object_count: 0,
        }];
        let repo = MockBucketRepo {
            buckets: buckets.clone(),
        };
        let use_case = ListBucketsUseCase::new(Arc::new(repo));

        let result = use_case.execute("user-1").await;
        assert!(result.is_ok());
        assert_eq!(result.unwrap().len(), 1);
    }
}
