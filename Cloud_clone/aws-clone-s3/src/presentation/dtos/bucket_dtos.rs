use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use crate::domain::entities::Bucket;

#[derive(Debug, Deserialize, ToSchema)]
pub struct CreateBucketRequest {
    pub name: String,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct BucketResponse {
    pub name: String,
    pub owner_id: String,
    pub owner_email: String,
    pub created_at: String,
    pub updated_at: String,
    pub object_count: u64,
}

impl From<Bucket> for BucketResponse {
    fn from(bucket: Bucket) -> Self {
        Self {
            name: bucket.name,
            owner_id: bucket.owner_id,
            owner_email: bucket.owner_email,
            created_at: bucket.created_at,
            updated_at: bucket.updated_at,
            object_count: bucket.object_count,
        }
    }
}

#[derive(Debug, Serialize, ToSchema)]
pub struct BucketListResponse {
    pub buckets: Vec<BucketResponse>,
    pub total: u64,
}
