// Buckets table
pub const BUCKETS_TABLE: &str = "s3-buckets";

// Objects table
pub const OBJECTS_TABLE: &str = "s3-objects";

// Common attribute names
pub const PK: &str = "pk";
pub const SK: &str = "sk";
pub const GSI1_PK: &str = "gsi1_pk";
pub const GSI1_SK: &str = "gsi1_sk";

// Bucket attributes
pub const ATTR_NAME: &str = "name";
pub const ATTR_OWNER_ID: &str = "owner_id";
pub const ATTR_OWNER_EMAIL: &str = "owner_email";
pub const ATTR_CREATED_AT: &str = "created_at";
pub const ATTR_UPDATED_AT: &str = "updated_at";
pub const ATTR_OBJECT_COUNT: &str = "object_count";

// Object attributes
pub const ATTR_KEY: &str = "key";
pub const ATTR_BUCKET_NAME: &str = "bucket_name";
pub const ATTR_CONTENT_TYPE: &str = "content_type";
pub const ATTR_CONTENT_LENGTH: &str = "content_length";
pub const ATTR_ETAG: &str = "etag";
pub const ATTR_LAST_MODIFIED: &str = "last_modified";
pub const ATTR_BODY: &str = "body";
pub const ATTR_ID: &str = "id";
