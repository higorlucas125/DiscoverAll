use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use crate::domain::entities::Object;

#[derive(Debug, Deserialize, ToSchema)]
pub struct PutObjectRequest {
    #[serde(default = "default_content_type")]
    pub content_type: Option<String>,
    /// Base64 encoded body content
    pub body: String,
}

fn default_content_type() -> Option<String> {
    None
}

#[derive(Debug, Serialize, ToSchema)]
pub struct ObjectResponse {
    pub id: String,
    pub key: String,
    pub bucket_name: String,
    pub content_type: String,
    pub content_length: u64,
    pub etag: String,
    pub last_modified: String,
    pub owner_id: String,
    pub body: Option<String>,
}

impl From<Object> for ObjectResponse {
    fn from(obj: Object) -> Self {
        Self {
            id: obj.id,
            key: obj.key,
            bucket_name: obj.bucket_name,
            content_type: obj.content_type,
            content_length: obj.content_length,
            etag: obj.etag,
            last_modified: obj.last_modified,
            owner_id: obj.owner_id,
            body: Some(obj.body),
        }
    }
}

#[derive(Debug, Serialize, ToSchema)]
pub struct ObjectListResponse {
    pub objects: Vec<ObjectSummary>,
    pub prefix: Option<String>,
    pub total: u64,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct ObjectSummary {
    pub key: String,
    pub content_type: String,
    pub content_length: u64,
    pub etag: String,
    pub last_modified: String,
    pub owner_id: String,
}

impl From<Object> for ObjectSummary {
    fn from(obj: Object) -> Self {
        Self {
            key: obj.key,
            content_type: obj.content_type,
            content_length: obj.content_length,
            etag: obj.etag,
            last_modified: obj.last_modified,
            owner_id: obj.owner_id,
        }
    }
}
