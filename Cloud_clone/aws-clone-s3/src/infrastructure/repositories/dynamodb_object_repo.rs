use async_trait::async_trait;
use aws_sdk_dynamodb::types::AttributeValue;
use aws_sdk_dynamodb::Client;

use crate::application::ports::object_repository::{ListObjectsResult, ObjectRepository};
use crate::domain::entities::Object;
use crate::domain::errors::S3Error;

use super::schema::{
    ATTR_BODY, ATTR_BUCKET_NAME, ATTR_CONTENT_LENGTH, ATTR_CONTENT_TYPE, ATTR_CREATED_AT,
    ATTR_ETAG, ATTR_ID, ATTR_KEY, ATTR_LAST_MODIFIED, ATTR_OWNER_ID, ATTR_UPDATED_AT,
    OBJECTS_TABLE, PK, SK,
};

pub struct DynamoDbObjectRepo {
    client: Client,
}

impl DynamoDbObjectRepo {
    pub fn new(client: Client) -> Self {
        Self { client }
    }

    fn object_from_item(
        item: &std::collections::HashMap<String, AttributeValue>,
    ) -> Result<Object, S3Error> {
        Ok(Object {
            id: get_string_field(item, ATTR_ID)?,
            key: get_string_field(item, ATTR_KEY)?,
            bucket_name: get_string_field(item, ATTR_BUCKET_NAME)?,
            content_type: get_string_field(item, ATTR_CONTENT_TYPE)?,
            content_length: get_u64_field(item, ATTR_CONTENT_LENGTH)?,
            etag: get_string_field(item, ATTR_ETAG)?,
            last_modified: get_string_field(item, ATTR_LAST_MODIFIED)?,
            owner_id: get_string_field(item, ATTR_OWNER_ID)?,
            body: get_string_field(item, ATTR_BODY)?,
        })
    }

    fn object_to_item(object: &Object) -> std::collections::HashMap<String, AttributeValue> {
        let mut item = std::collections::HashMap::new();
        item.insert(
            PK.to_string(),
            AttributeValue::S(format!("BUCKET#{}", object.bucket_name)),
        );
        item.insert(
            SK.to_string(),
            AttributeValue::S(format!("OBJECT#{}", object.key)),
        );
        item.insert(ATTR_ID.to_string(), AttributeValue::S(object.id.clone()));
        item.insert(ATTR_KEY.to_string(), AttributeValue::S(object.key.clone()));
        item.insert(
            ATTR_BUCKET_NAME.to_string(),
            AttributeValue::S(object.bucket_name.clone()),
        );
        item.insert(
            ATTR_CONTENT_TYPE.to_string(),
            AttributeValue::S(object.content_type.clone()),
        );
        item.insert(
            ATTR_CONTENT_LENGTH.to_string(),
            AttributeValue::N(object.content_length.to_string()),
        );
        item.insert(
            ATTR_ETAG.to_string(),
            AttributeValue::S(object.etag.clone()),
        );
        item.insert(
            ATTR_LAST_MODIFIED.to_string(),
            AttributeValue::S(object.last_modified.clone()),
        );
        item.insert(
            ATTR_CREATED_AT.to_string(),
            AttributeValue::S(object.last_modified.clone()),
        );
        item.insert(
            ATTR_UPDATED_AT.to_string(),
            AttributeValue::S(object.last_modified.clone()),
        );
        item.insert(
            ATTR_OWNER_ID.to_string(),
            AttributeValue::S(object.owner_id.clone()),
        );
        item.insert(
            ATTR_BODY.to_string(),
            AttributeValue::S(object.body.clone()),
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

        match self
            .client
            .create_table()
            .table_name(OBJECTS_TABLE)
            .attribute_definitions(pk)
            .attribute_definitions(sk)
            .key_schema(pk_key)
            .key_schema(sk_key)
            .billing_mode(aws_sdk_dynamodb::types::BillingMode::PayPerRequest)
            .send()
            .await
        {
            Ok(_) => tracing::info!("DynamoDB table created: {}", OBJECTS_TABLE),
            Err(e) => {
                if e.to_string().contains("Table already exists") {
                    tracing::debug!("Table already exists: {}", OBJECTS_TABLE);
                } else {
                    tracing::warn!("Failed to create table {}: {}", OBJECTS_TABLE, e);
                }
            }
        }
    }
}

#[async_trait]
impl ObjectRepository for DynamoDbObjectRepo {
    async fn put(&self, object: &Object) -> Result<Object, S3Error> {
        self.ensure_table_exists().await;

        let item = Self::object_to_item(object);
        self.client
            .put_item()
            .table_name(OBJECTS_TABLE)
            .set_item(Some(item))
            .send()
            .await
            .map_err(|e| S3Error::ValidationError(format!("Failed to put object: {}", e)))?;

        tracing::info!(
            "Object created: bucket={}, key={}",
            object.bucket_name,
            object.key
        );
        Ok(object.clone())
    }

    async fn get(&self, bucket_name: &str, key: &str) -> Result<Object, S3Error> {
        let pk = AttributeValue::S(format!("BUCKET#{}", bucket_name));
        let sk = AttributeValue::S(format!("OBJECT#{}", key));

        let result = self
            .client
            .get_item()
            .table_name(OBJECTS_TABLE)
            .key(PK, pk)
            .key(SK, sk)
            .send()
            .await
            .map_err(|e| S3Error::ObjectNotFound(format!("DynamoDB error: {}", e)))?;

        match result.item {
            Some(item) => Self::object_from_item(&item),
            None => Err(S3Error::ObjectNotFound(format!(
                "Object not found: {}/{}",
                bucket_name, key
            ))),
        }
    }

    async fn list(
        &self,
        bucket_name: &str,
        prefix: Option<&str>,
    ) -> Result<ListObjectsResult, S3Error> {
        self.ensure_table_exists().await;

        let pk = AttributeValue::S(format!("BUCKET#{}", bucket_name));

        let mut query = self
            .client
            .query()
            .table_name(OBJECTS_TABLE)
            .key_condition_expression("pk = :pk AND begins_with(sk, :sk_prefix)")
            .expression_attribute_values(":pk", pk)
            .expression_attribute_values(":sk_prefix", AttributeValue::S("OBJECT#".to_string()));

        // If prefix is specified, filter by key prefix
        if let Some(prefix_str) = prefix {
            query = query
                .filter_expression("begins_with(#key, :prefix)")
                .expression_attribute_names("#key", ATTR_KEY)
                .expression_attribute_values(":prefix", AttributeValue::S(prefix_str.to_string()));
        }

        let result = query
            .send()
            .await
            .map_err(|e| S3Error::ObjectNotFound(format!("DynamoDB error: {}", e)))?;

        let items: Vec<std::collections::HashMap<String, AttributeValue>> =
            result.items.unwrap_or_default();

        let objects: Vec<Object> = items
            .iter()
            .filter_map(|item| Self::object_from_item(item).ok())
            .collect();

        Ok(ListObjectsResult {
            objects,
            prefix: prefix.map(|s| s.to_string()),
        })
    }

    async fn delete(&self, bucket_name: &str, key: &str) -> Result<(), S3Error> {
        let pk = AttributeValue::S(format!("BUCKET#{}", bucket_name));
        let sk = AttributeValue::S(format!("OBJECT#{}", key));

        self.client
            .delete_item()
            .table_name(OBJECTS_TABLE)
            .key(PK, pk)
            .key(SK, sk)
            .send()
            .await
            .map_err(|e| S3Error::ObjectNotFound(format!("Failed to delete object: {}", e)))?;

        tracing::info!("Object deleted: {}/{}", bucket_name, key);
        Ok(())
    }

    async fn head(&self, bucket_name: &str, key: &str) -> Result<Object, S3Error> {
        // head is same as get but without body for efficiency
        // In DynamoDB, we need to get the full item
        self.get(bucket_name, key).await
    }

    async fn count_by_bucket(&self, bucket_name: &str) -> Result<u64, S3Error> {
        self.ensure_table_exists().await;

        let pk = AttributeValue::S(format!("BUCKET#{}", bucket_name));

        let result = self
            .client
            .query()
            .table_name(OBJECTS_TABLE)
            .key_condition_expression("pk = :pk AND begins_with(sk, :sk_prefix)")
            .expression_attribute_values(":pk", pk)
            .expression_attribute_values(":sk_prefix", AttributeValue::S("OBJECT#".to_string()))
            .select(aws_sdk_dynamodb::types::Select::Count)
            .send()
            .await
            .map_err(|e| S3Error::ObjectNotFound(format!("DynamoDB error: {}", e)))?;

        Ok(result.count() as u64)
    }
}

fn get_string_field(
    item: &std::collections::HashMap<String, AttributeValue>,
    field: &str,
) -> Result<String, S3Error> {
    item.get(field)
        .and_then(|v| v.as_s().ok())
        .cloned()
        .ok_or_else(|| S3Error::ObjectNotFound(format!("Field {} not found", field)))
}

fn get_u64_field(
    item: &std::collections::HashMap<String, AttributeValue>,
    field: &str,
) -> Result<u64, S3Error> {
    item.get(field)
        .and_then(|v| v.as_n().ok())
        .and_then(|n| n.parse().ok())
        .ok_or_else(|| S3Error::ObjectNotFound(format!("Field {} not found", field)))
}
