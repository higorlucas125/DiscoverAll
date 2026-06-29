use async_trait::async_trait;
use aws_sdk_dynamodb::types::AttributeValue;
use aws_sdk_dynamodb::Client;

use crate::application::ports::bucket_repository::BucketRepository;
use crate::domain::entities::Bucket;
use crate::domain::errors::S3Error;

use super::schema::{
    ATTR_CREATED_AT, ATTR_NAME, ATTR_OBJECT_COUNT, ATTR_OWNER_EMAIL, ATTR_OWNER_ID,
    ATTR_UPDATED_AT, BUCKETS_TABLE, GSI1_PK, GSI1_SK, PK, SK,
};

pub struct DynamoDbBucketRepo {
    client: Client,
}

impl DynamoDbBucketRepo {
    pub fn new(client: Client) -> Self {
        Self { client }
    }

    fn bucket_from_item(
        item: &std::collections::HashMap<String, AttributeValue>,
    ) -> Result<Bucket, S3Error> {
        Ok(Bucket {
            name: get_string_field(item, ATTR_NAME)?,
            owner_id: get_string_field(item, ATTR_OWNER_ID)?,
            owner_email: get_string_field(item, ATTR_OWNER_EMAIL)?,
            created_at: get_string_field(item, ATTR_CREATED_AT)?,
            updated_at: get_string_field(item, ATTR_UPDATED_AT)?,
            object_count: get_u64_field(item, ATTR_OBJECT_COUNT)?,
        })
    }

    fn bucket_to_item(bucket: &Bucket) -> std::collections::HashMap<String, AttributeValue> {
        let mut item = std::collections::HashMap::new();
        item.insert(
            PK.to_string(),
            AttributeValue::S(format!("BUCKET#{}", bucket.name)),
        );
        item.insert(
            SK.to_string(),
            AttributeValue::S(format!("METADATA#{}", bucket.name)),
        );
        item.insert(
            GSI1_PK.to_string(),
            AttributeValue::S(format!("OWNER#{}", bucket.owner_id)),
        );
        item.insert(
            GSI1_SK.to_string(),
            AttributeValue::S(format!("BUCKET#{}", bucket.name)),
        );
        item.insert(
            ATTR_NAME.to_string(),
            AttributeValue::S(bucket.name.clone()),
        );
        item.insert(
            ATTR_OWNER_ID.to_string(),
            AttributeValue::S(bucket.owner_id.clone()),
        );
        item.insert(
            ATTR_OWNER_EMAIL.to_string(),
            AttributeValue::S(bucket.owner_email.clone()),
        );
        item.insert(
            ATTR_CREATED_AT.to_string(),
            AttributeValue::S(bucket.created_at.clone()),
        );
        item.insert(
            ATTR_UPDATED_AT.to_string(),
            AttributeValue::S(bucket.updated_at.clone()),
        );
        item.insert(
            ATTR_OBJECT_COUNT.to_string(),
            AttributeValue::N(bucket.object_count.to_string()),
        );
        item
    }

    async fn ensure_table_exists(&self) {
        let pk = aws_sdk_dynamodb::types::AttributeDefinition::builder()
            .attribute_name(PK)
            .attribute_type(aws_sdk_dynamodb::types::ScalarAttributeType::S)
            .build()
            .expect("valid attribute definition");

        let sk = aws_sdk_dynamodb::types::AttributeDefinition::builder()
            .attribute_name(SK)
            .attribute_type(aws_sdk_dynamodb::types::ScalarAttributeType::S)
            .build()
            .expect("valid attribute definition");

        let gsi1_pk = aws_sdk_dynamodb::types::AttributeDefinition::builder()
            .attribute_name(GSI1_PK)
            .attribute_type(aws_sdk_dynamodb::types::ScalarAttributeType::S)
            .build()
            .expect("valid attribute definition");

        let gsi1_sk = aws_sdk_dynamodb::types::AttributeDefinition::builder()
            .attribute_name(GSI1_SK)
            .attribute_type(aws_sdk_dynamodb::types::ScalarAttributeType::S)
            .build()
            .expect("valid attribute definition");

        let pk_key = aws_sdk_dynamodb::types::KeySchemaElement::builder()
            .attribute_name(PK)
            .key_type(aws_sdk_dynamodb::types::KeyType::Hash)
            .build()
            .expect("valid key schema");

        let sk_key = aws_sdk_dynamodb::types::KeySchemaElement::builder()
            .attribute_name(SK)
            .key_type(aws_sdk_dynamodb::types::KeyType::Range)
            .build()
            .expect("valid key schema");

        let gsi_pk_key = aws_sdk_dynamodb::types::KeySchemaElement::builder()
            .attribute_name(GSI1_PK)
            .key_type(aws_sdk_dynamodb::types::KeyType::Hash)
            .build()
            .expect("valid key schema");

        let gsi_sk_key = aws_sdk_dynamodb::types::KeySchemaElement::builder()
            .attribute_name(GSI1_SK)
            .key_type(aws_sdk_dynamodb::types::KeyType::Range)
            .build()
            .expect("valid key schema");

        let gsi = aws_sdk_dynamodb::types::GlobalSecondaryIndex::builder()
            .index_name("gsi1")
            .key_schema(gsi_pk_key)
            .key_schema(gsi_sk_key)
            .projection(
                aws_sdk_dynamodb::types::Projection::builder()
                    .projection_type(aws_sdk_dynamodb::types::ProjectionType::All)
                    .build(),
            )
            .build()
            .expect("valid GSI");

        match self
            .client
            .create_table()
            .table_name(BUCKETS_TABLE)
            .attribute_definitions(pk)
            .attribute_definitions(sk)
            .attribute_definitions(gsi1_pk)
            .attribute_definitions(gsi1_sk)
            .key_schema(pk_key)
            .key_schema(sk_key)
            .global_secondary_indexes(gsi)
            .billing_mode(aws_sdk_dynamodb::types::BillingMode::PayPerRequest)
            .send()
            .await
        {
            Ok(_) => tracing::info!("DynamoDB table created: {}", BUCKETS_TABLE),
            Err(e) => {
                if e.to_string().contains("Table already exists") {
                    tracing::debug!("Table already exists: {}", BUCKETS_TABLE);
                } else {
                    tracing::warn!("Failed to create table {}: {}", BUCKETS_TABLE, e);
                }
            }
        }
    }
}

#[async_trait]
impl BucketRepository for DynamoDbBucketRepo {
    async fn create(&self, bucket: &Bucket) -> Result<Bucket, S3Error> {
        self.ensure_table_exists().await;

        let item = Self::bucket_to_item(bucket);
        self.client
            .put_item()
            .table_name(BUCKETS_TABLE)
            .set_item(Some(item))
            .condition_expression("attribute_not_exists(pk)")
            .send()
            .await
            .map_err(|e| S3Error::BucketAlreadyExists(format!("Failed to create bucket: {}", e)))?;

        tracing::info!("Bucket created: {}", bucket.name);
        Ok(bucket.clone())
    }

    async fn find_by_name(&self, name: &str) -> Result<Bucket, S3Error> {
        let pk = AttributeValue::S(format!("BUCKET#{}", name));
        let sk = AttributeValue::S(format!("METADATA#{}", name));

        let result = self
            .client
            .get_item()
            .table_name(BUCKETS_TABLE)
            .key(PK, pk)
            .key(SK, sk)
            .send()
            .await
            .map_err(|e| S3Error::BucketNotFound(format!("DynamoDB error: {}", e)))?;

        match result.item {
            Some(item) => Self::bucket_from_item(&item),
            None => Err(S3Error::BucketNotFound(format!(
                "Bucket not found: {}",
                name
            ))),
        }
    }

    async fn find_by_owner(&self, owner_id: &str) -> Result<Vec<Bucket>, S3Error> {
        self.ensure_table_exists().await;

        let result = self
            .client
            .query()
            .table_name(BUCKETS_TABLE)
            .index_name("gsi1")
            .key_condition_expression("#gsi1_pk = :owner")
            .expression_attribute_names("#gsi1_pk", GSI1_PK)
            .expression_attribute_values(":owner", AttributeValue::S(format!("OWNER#{}", owner_id)))
            .send()
            .await
            .map_err(|e| S3Error::BucketNotFound(format!("DynamoDB error: {}", e)))?;

        let items: Vec<std::collections::HashMap<String, AttributeValue>> =
            result.items.unwrap_or_default();

        let buckets: Vec<Bucket> = items
            .iter()
            .filter_map(|item| Self::bucket_from_item(item).ok())
            .collect();

        Ok(buckets)
    }

    async fn update(&self, bucket: &Bucket) -> Result<Bucket, S3Error> {
        let item = Self::bucket_to_item(bucket);
        self.client
            .put_item()
            .table_name(BUCKETS_TABLE)
            .set_item(Some(item))
            .send()
            .await
            .map_err(|e| S3Error::BucketNotFound(format!("Failed to update bucket: {}", e)))?;

        tracing::info!("Bucket updated: {}", bucket.name);
        Ok(bucket.clone())
    }

    async fn delete(&self, name: &str) -> Result<(), S3Error> {
        let pk = AttributeValue::S(format!("BUCKET#{}", name));
        let sk = AttributeValue::S(format!("METADATA#{}", name));

        self.client
            .delete_item()
            .table_name(BUCKETS_TABLE)
            .key(PK, pk)
            .key(SK, sk)
            .send()
            .await
            .map_err(|e| S3Error::BucketNotFound(format!("Failed to delete bucket: {}", e)))?;

        tracing::info!("Bucket deleted: {}", name);
        Ok(())
    }

    async fn exists(&self, name: &str) -> Result<bool, S3Error> {
        let pk = AttributeValue::S(format!("BUCKET#{}", name));
        let sk = AttributeValue::S(format!("METADATA#{}", name));

        let result = self
            .client
            .get_item()
            .table_name(BUCKETS_TABLE)
            .key(PK, pk)
            .key(SK, sk)
            .send()
            .await
            .map_err(|e| S3Error::BucketNotFound(format!("DynamoDB error: {}", e)))?;

        Ok(result.item.is_some())
    }
}

fn get_string_field(
    item: &std::collections::HashMap<String, AttributeValue>,
    field: &str,
) -> Result<String, S3Error> {
    item.get(field)
        .and_then(|v| v.as_s().ok())
        .cloned()
        .ok_or_else(|| S3Error::BucketNotFound(format!("Field {} not found", field)))
}

fn get_u64_field(
    item: &std::collections::HashMap<String, AttributeValue>,
    field: &str,
) -> Result<u64, S3Error> {
    item.get(field)
        .and_then(|v| v.as_n().ok())
        .and_then(|n| n.parse().ok())
        .ok_or_else(|| S3Error::BucketNotFound(format!("Field {} not found", field)))
}
