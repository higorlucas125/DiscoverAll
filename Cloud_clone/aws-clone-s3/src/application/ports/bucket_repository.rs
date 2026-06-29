use crate::domain::entities::Bucket;
use crate::domain::errors::S3Error;

#[async_trait::async_trait]
pub trait BucketRepository: Send + Sync {
    async fn create(&self, bucket: &Bucket) -> Result<Bucket, S3Error>;
    async fn find_by_name(&self, name: &str) -> Result<Bucket, S3Error>;
    async fn find_by_owner(&self, owner_id: &str) -> Result<Vec<Bucket>, S3Error>;
    async fn update(&self, bucket: &Bucket) -> Result<Bucket, S3Error>;
    async fn delete(&self, name: &str) -> Result<(), S3Error>;
    async fn exists(&self, name: &str) -> Result<bool, S3Error>;
}
