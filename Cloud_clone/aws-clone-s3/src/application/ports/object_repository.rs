use crate::domain::entities::Object;
use crate::domain::errors::S3Error;

#[derive(Debug, Clone)]
pub struct ListObjectsResult {
    pub objects: Vec<Object>,
    pub prefix: Option<String>,
}

#[async_trait::async_trait]
pub trait ObjectRepository: Send + Sync {
    async fn put(&self, object: &Object) -> Result<Object, S3Error>;
    async fn get(&self, bucket_name: &str, key: &str) -> Result<Object, S3Error>;
    async fn list(
        &self,
        bucket_name: &str,
        prefix: Option<&str>,
    ) -> Result<ListObjectsResult, S3Error>;
    async fn delete(&self, bucket_name: &str, key: &str) -> Result<(), S3Error>;
    async fn head(&self, bucket_name: &str, key: &str) -> Result<Object, S3Error>;
    async fn count_by_bucket(&self, bucket_name: &str) -> Result<u64, S3Error>;
}
