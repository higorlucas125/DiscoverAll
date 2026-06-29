use std::sync::Arc;

use crate::application::ports::object_repository::ObjectRepository;
use crate::domain::entities::Object;
use crate::domain::errors::S3Error;

#[derive(Clone)]
pub struct GetObjectUseCase {
    object_repository: Arc<dyn ObjectRepository>,
}

impl GetObjectUseCase {
    pub fn new(object_repository: Arc<dyn ObjectRepository>) -> Self {
        Self { object_repository }
    }

    pub async fn execute(&self, bucket_name: &str, key: &str) -> Result<Object, S3Error> {
        self.object_repository.get(bucket_name, key).await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::application::ports::object_repository::ListObjectsResult;
    use async_trait::async_trait;
    use base64::Engine;
    use std::sync::Arc;

    struct MockObjectRepo {
        objects: Vec<Object>,
    }

    #[async_trait]
    impl ObjectRepository for MockObjectRepo {
        async fn put(&self, _object: &Object) -> Result<Object, S3Error> {
            Ok(_object.clone())
        }
        async fn get(&self, _bucket_name: &str, key: &str) -> Result<Object, S3Error> {
            self.objects
                .iter()
                .find(|o| o.key == key)
                .cloned()
                .ok_or_else(|| S3Error::ObjectNotFound(key.to_string()))
        }
        async fn list(
            &self,
            _bucket_name: &str,
            _prefix: Option<&str>,
        ) -> Result<ListObjectsResult, S3Error> {
            Ok(ListObjectsResult {
                objects: self.objects.clone(),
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
            Ok(self.objects.len() as u64)
        }
    }

    #[tokio::test]
    async fn test_get_object_found() {
        let object = Object {
            id: "1".to_string(),
            key: "test.txt".to_string(),
            bucket_name: "my-bucket".to_string(),
            content_type: "text/plain".to_string(),
            content_length: 13,
            etag: "abc".to_string(),
            last_modified: "".to_string(),
            owner_id: "user-1".to_string(),
            body: base64::engine::general_purpose::STANDARD.encode(b"Hello, World!"),
        };
        let repo = MockObjectRepo {
            objects: vec![object.clone()],
        };
        let use_case = GetObjectUseCase::new(Arc::new(repo));

        let result = use_case.execute("my-bucket", "test.txt").await;
        assert!(result.is_ok());
        assert_eq!(result.unwrap().key, "test.txt");
    }

    #[tokio::test]
    async fn test_get_object_not_found() {
        let repo = MockObjectRepo { objects: vec![] };
        let use_case = GetObjectUseCase::new(Arc::new(repo));

        let result = use_case.execute("my-bucket", "nonexistent").await;
        assert!(result.is_err());
    }
}
