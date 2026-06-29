use super::schema::{
    ATTR_CREATED_AT, ATTR_EMAIL, ATTR_ID, ATTR_NAME, ATTR_PASSWORD_HASH, ATTR_ROLE,
    ATTR_UPDATED_AT, GSI1_PK, GSI1_SK, PK, SK, TABLE_NAME,
};
use crate::application::ports::user_repository::UserRepository;
use crate::domain::entities::User;
use crate::domain::errors::DomainError;
use async_trait::async_trait;
use aws_sdk_dynamodb::types::AttributeValue;
use aws_sdk_dynamodb::Client;

pub struct DynamoDbUserRepo {
    client: Client,
}

impl DynamoDbUserRepo {
    pub fn new(client: Client) -> Self {
        Self { client }
    }

    fn user_from_item(
        item: &std::collections::HashMap<String, AttributeValue>,
    ) -> Result<User, DomainError> {
        Ok(User {
            id: get_string_field(item, ATTR_ID)?,
            name: get_string_field(item, ATTR_NAME)?,
            email: get_string_field(item, ATTR_EMAIL)?,
            password_hash: get_string_field(item, ATTR_PASSWORD_HASH)?,
            role: get_string_field(item, ATTR_ROLE)?,
            created_at: get_string_field(item, ATTR_CREATED_AT)?,
            updated_at: get_string_field(item, ATTR_UPDATED_AT)?,
        })
    }

    fn user_to_item(user: &User) -> std::collections::HashMap<String, AttributeValue> {
        let mut item = std::collections::HashMap::new();
        item.insert(
            PK.to_string(),
            AttributeValue::S(format!("USER#{}", user.id)),
        );
        item.insert(
            SK.to_string(),
            AttributeValue::S(format!("PROFILE#{}", user.id)),
        );
        item.insert(
            GSI1_PK.to_string(),
            AttributeValue::S(format!("EMAIL#{}", user.email)),
        );
        item.insert(
            GSI1_SK.to_string(),
            AttributeValue::S(format!("USER#{}", user.id)),
        );
        item.insert(ATTR_ID.to_string(), AttributeValue::S(user.id.clone()));
        item.insert(ATTR_NAME.to_string(), AttributeValue::S(user.name.clone()));
        item.insert(
            ATTR_EMAIL.to_string(),
            AttributeValue::S(user.email.clone()),
        );
        item.insert(
            ATTR_PASSWORD_HASH.to_string(),
            AttributeValue::S(user.password_hash.clone()),
        );
        item.insert(ATTR_ROLE.to_string(), AttributeValue::S(user.role.clone()));
        item.insert(
            ATTR_CREATED_AT.to_string(),
            AttributeValue::S(user.created_at.clone()),
        );
        item.insert(
            ATTR_UPDATED_AT.to_string(),
            AttributeValue::S(user.updated_at.clone()),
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
            .index_name("email-index")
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
            .table_name(TABLE_NAME)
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
            Ok(_) => tracing::info!("DynamoDB table created: {}", TABLE_NAME),
            Err(e) => {
                if e.to_string().contains("Table already exists") {
                    tracing::debug!("Table already exists: {}", TABLE_NAME);
                } else {
                    tracing::warn!("Failed to create table: {}", e);
                }
            }
        }
    }
}

#[async_trait]
impl UserRepository for DynamoDbUserRepo {
    async fn create(&self, user: &User) -> Result<User, DomainError> {
        self.ensure_table_exists().await;

        let item = Self::user_to_item(user);
        self.client
            .put_item()
            .table_name(TABLE_NAME)
            .set_item(Some(item))
            .condition_expression("attribute_not_exists(pk)")
            .send()
            .await
            .map_err(|e| DomainError::AlreadyExists(format!("Failed to create user: {}", e)))?;

        tracing::info!("User created: {}", user.id);
        Ok(user.clone())
    }

    async fn find_by_id(&self, id: &str) -> Result<User, DomainError> {
        let pk = AttributeValue::S(format!("USER#{}", id));
        let sk = AttributeValue::S(format!("PROFILE#{}", id));

        let result = self
            .client
            .get_item()
            .table_name(TABLE_NAME)
            .key(PK, pk)
            .key(SK, sk)
            .send()
            .await
            .map_err(|e| DomainError::NotFound(format!("DynamoDB error: {}", e)))?;

        match result.item {
            Some(item) => Self::user_from_item(&item),
            None => Err(DomainError::NotFound(format!("User not found: {}", id))),
        }
    }

    async fn find_by_email(&self, email: &str) -> Result<User, DomainError> {
        self.ensure_table_exists().await;

        let result = self
            .client
            .query()
            .table_name(TABLE_NAME)
            .index_name("email-index")
            .key_condition_expression("#gsi1_pk = :email")
            .expression_attribute_names("#gsi1_pk", GSI1_PK)
            .expression_attribute_values(
                ":email",
                AttributeValue::S(format!("EMAIL#{}", email.to_lowercase())),
            )
            .send()
            .await
            .map_err(|e| DomainError::NotFound(format!("DynamoDB error: {}", e)))?;

        match result.items.and_then(|items| items.into_iter().next()) {
            Some(item) => Self::user_from_item(&item),
            None => Err(DomainError::NotFound(format!("User not found: {}", email))),
        }
    }

    async fn find_all(&self) -> Result<Vec<User>, DomainError> {
        self.ensure_table_exists().await;

        let result = self
            .client
            .scan()
            .table_name(TABLE_NAME)
            .limit(100)
            .send()
            .await
            .map_err(|e| DomainError::NotFound(format!("DynamoDB error: {}", e)))?;

        let items: Vec<std::collections::HashMap<String, AttributeValue>> =
            result.items.unwrap_or_default();

        let users: Vec<User> = items
            .iter()
            .filter_map(|item| Self::user_from_item(item).ok())
            .collect();

        Ok(users)
    }

    async fn update(&self, user: &User) -> Result<User, DomainError> {
        let item = Self::user_to_item(user);
        self.client
            .put_item()
            .table_name(TABLE_NAME)
            .set_item(Some(item))
            .send()
            .await
            .map_err(|e| DomainError::NotFound(format!("Failed to update user: {}", e)))?;

        tracing::info!("User updated: {}", user.id);
        Ok(user.clone())
    }

    async fn delete(&self, id: &str) -> Result<(), DomainError> {
        let pk = AttributeValue::S(format!("USER#{}", id));
        let sk = AttributeValue::S(format!("PROFILE#{}", id));

        self.client
            .delete_item()
            .table_name(TABLE_NAME)
            .key(PK, pk)
            .key(SK, sk)
            .send()
            .await
            .map_err(|e| DomainError::NotFound(format!("Failed to delete user: {}", e)))?;

        tracing::info!("User deleted: {}", id);
        Ok(())
    }

    async fn count(&self) -> Result<u64, DomainError> {
        self.ensure_table_exists().await;

        let result = self
            .client
            .scan()
            .table_name(TABLE_NAME)
            .select(aws_sdk_dynamodb::types::Select::Count)
            .send()
            .await
            .map_err(|e| DomainError::NotFound(format!("DynamoDB error: {}", e)))?;

        Ok(result.count() as u64)
    }
}

fn get_string_field(
    item: &std::collections::HashMap<String, AttributeValue>,
    field: &str,
) -> Result<String, DomainError> {
    item.get(field)
        .and_then(|v| v.as_s().ok())
        .cloned()
        .ok_or_else(|| DomainError::NotFound(format!("Field {} not found", field)))
}
