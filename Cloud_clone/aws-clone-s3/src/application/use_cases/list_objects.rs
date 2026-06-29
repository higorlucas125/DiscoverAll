use std::sync::Arc;

use crate::application::ports::object_repository::{ListObjectsResult, ObjectRepository};
use crate::domain::errors::S3Error;

#[derive(Clone)]
pub struct ListObjectsUseCase {
    object_repository: Arc<dyn ObjectRepository>,
}

impl ListObjectsUseCase {
    pub fn new(object_repository: Arc<dyn ObjectRepository>) -> Self {
        Self { object_repository }
    }

    pub async fn execute(
        &self,
        bucket_name: &str,
        prefix: Option<&str>,
    ) -> Result<ListObjectsResult, S3Error> {
        self.object_repository.list(bucket_name, prefix).await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::entities::Object;
    use async_trait::async_trait;
    use std::sync::Arc;

    struct MockObjectRepo {
        objects: Vec<Object>,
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
            let filtered = match _prefix {
                Some(prefix) => self
                    .objects
                    .iter()
                    .filter(|o| o.key.starts_with(prefix))
                    .cloned()
                    .collect(),
                None => self.objects.clone(),
            };
            Ok(ListObjectsResult {
                objects: filtered,
                prefix: _prefix.map(|s| s.to_string()),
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
    async fn test_list_objects() {
        let objects = vec![
            Object {
                id: "1".to_string(),
                key: "images/photo.png".to_string(),
                bucket_name: "my-bucket".to_string(),
                content_type: "image/png".to_string(),
                content_length: 100,
                etag: "abc".to_string(),
                last_modified: "".to_string(),
                owner_id: "user-1".to_string(),
                body: "".to_string(),
            },
            Object {
                id: "2".to_string(),
                key: "docs/readme.md".to_string(),
                bucket_name: "my-bucket".to_string(),
                content_type: "text/markdown".to_string(),
                content_length: 200,
                etag: "def".to_string(),
                last_modified: "".to_string(),
                owner_id: "user-1".to_string(),
                body: "".to_string(),
            },
        ];
        let repo = MockObjectRepo { objects };
        let use_case = ListObjectsUseCase::new(Arc::new(repo));

        let result = use_case.execute("my-bucket", Some("images/")).await;
        assert!(result.is_ok());
        let list_result = result.unwrap();
        assert_eq!(list_result.objects.len(), 1);
        assert_eq!(list_result.objects[0].key, "images/photo.png");
    }

    #[tokio::test]
    async fn test_list_objects_no_prefix() {
        let objects = vec![
            Object {
                id: "1".to_string(),
                key: "a.txt".to_string(),
                bucket_name: "my-bucket".to_string(),
                content_type: "text/plain".to_string(),
                content_length: 10,
                etag: "abc".to_string(),
                last_modified: "".to_string(),
                owner_id: "user-1".to_string(),
                body: "".to_string(),
            },
            Object {
                id: "2".to_string(),
                key: "b.txt".to_string(),
                bucket_name: "my-bucket".to_string(),
                content_type: "text/plain".to_string(),
                content_length: 20,
                etag: "def".to_string(),
                last_modified: "".to_string(),
                owner_id: "user-1".to_string(),
                body: "".to_string(),
            },
        ];
        let repo = MockObjectRepo { objects };
        let use_case = ListObjectsUseCase::new(Arc::new(repo));

        let result = use_case.execute("my-bucket", None).await;
        assert!(result.is_ok());
        assert_eq!(result.unwrap().objects.len(), 2);
    }
}
