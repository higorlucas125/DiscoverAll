use std::sync::Arc;

use crate::application::ports::bucket_repository::BucketRepository;
use crate::application::ports::object_repository::ObjectRepository;
use crate::domain::errors::S3Error;

#[derive(Clone)]
pub struct DeleteBucketUseCase {
    bucket_repository: Arc<dyn BucketRepository>,
    object_repository: Arc<dyn ObjectRepository>,
}

impl DeleteBucketUseCase {
    pub fn new(
        bucket_repository: Arc<dyn BucketRepository>,
        object_repository: Arc<dyn ObjectRepository>,
    ) -> Self {
        Self {
            bucket_repository,
            object_repository,
        }
    }

    pub async fn execute(&self, name: &str, owner_id: &str) -> Result<(), S3Error> {
        let bucket = self.bucket_repository.find_by_name(name).await?;

        // Only owner can delete
        if bucket.owner_id != owner_id {
            return Err(S3Error::Forbidden(
                "Only the bucket owner can delete the bucket".to_string(),
            ));
        }

        // Check if bucket is empty
        let object_count = self.object_repository.count_by_bucket(name).await?;
        if object_count > 0 {
            return Err(S3Error::BucketNotEmpty(format!(
                "Bucket '{}' is not empty ({} objects)",
                name, object_count
            )));
        }

        self.bucket_repository.delete(name).await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::application::ports::object_repository::ListObjectsResult;
    use crate::domain::entities::Object;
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
            Err(S3Error::BucketNotFound("not found".to_string()))
        }
        async fn delete(&self, _name: &str) -> Result<(), S3Error> {
            Ok(())
        }
        async fn exists(&self, _name: &str) -> Result<bool, S3Error> {
            Ok(false)
        }
    }

    struct MockObjectRepo {
        count: u64,
    }

    #[async_trait]
    impl ObjectRepository for MockObjectRepo {
        async fn put(&self, _object: &Object) -> Result<Object, S3Error> {
            Ok(_object.clone())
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
            Ok(self.count)
        }
    }

    #[tokio::test]
    async fn test_delete_empty_bucket() {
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
        let object_repo = MockObjectRepo { count: 0 };
        let use_case = DeleteBucketUseCase::new(Arc::new(bucket_repo), Arc::new(object_repo));

        let result = use_case.execute("my-bucket", "user-1").await;
        assert!(result.is_ok());
    }

    #[tokio::test]
    async fn test_delete_non_empty_bucket() {
        let bucket = crate::domain::entities::Bucket {
            name: "my-bucket".to_string(),
            owner_id: "user-1".to_string(),
            owner_email: "user@example.com".to_string(),
            created_at: "".to_string(),
            updated_at: "".to_string(),
            object_count: 1,
        };
        let bucket_repo = MockBucketRepo {
            buckets: vec![bucket],
        };
        let object_repo = MockObjectRepo { count: 1 };
        let use_case = DeleteBucketUseCase::new(Arc::new(bucket_repo), Arc::new(object_repo));

        let result = use_case.execute("my-bucket", "user-1").await;
        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), S3Error::BucketNotEmpty(_)));
    }

    #[tokio::test]
    async fn test_delete_bucket_not_owner() {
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
        let object_repo = MockObjectRepo { count: 0 };
        let use_case = DeleteBucketUseCase::new(Arc::new(bucket_repo), Arc::new(object_repo));

        let result = use_case.execute("my-bucket", "user-2").await;
        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), S3Error::Forbidden(_)));
    }
}
