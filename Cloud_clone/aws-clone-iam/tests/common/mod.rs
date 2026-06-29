// Common test helpers for integration tests
// In a real environment, this would set up DynamoDB Local test containers

use std::sync::Arc;

use aws_sdk_dynamodb::Client;
use aws_sdk_dynamodb::config::Region;

/// Creates a DynamoDB client pointing to local instance
pub async fn create_local_dynamodb_client() -> Client {
    let config = aws_config::from_env()
        .region(Region::new("us-east-1"))
        .endpoint_url("http://localhost:8000")
        .load()
        .await;

    Client::new(&config)
}

/// Helper to create an Arc<dyn UserRepository> for testing
pub fn create_mock_user_repo() -> Arc<dyn crate::application::ports::user_repository::UserRepository> {
    use async_trait::async_trait;
    use crate::domain::entities::User;
    use crate::domain::errors::DomainError;
    use crate::application::ports::user_repository::UserRepository;
    use std::sync::Mutex;

    #[derive(Clone)]
    struct InMemoryUserRepo {
        users: Arc<Mutex<Vec<User>>>,
    }

    #[async_trait]
    impl UserRepository for InMemoryUserRepo {
        async fn create(&self, user: &User) -> Result<User, DomainError> {
            let mut users = self.users.lock().unwrap();
            if users.iter().any(|u| u.email == user.email) {
                return Err(DomainError::AlreadyExists("User already exists".to_string()));
            }
            users.push(user.clone());
            Ok(user.clone())
        }
        async fn find_by_id(&self, id: &str) -> Result<User, DomainError> {
            let users = self.users.lock().unwrap();
            users.iter().find(|u| u.id == id).cloned()
                .ok_or_else(|| DomainError::NotFound(id.to_string()))
        }
        async fn find_by_email(&self, email: &str) -> Result<User, DomainError> {
            let users = self.users.lock().unwrap();
            users.iter().find(|u| u.email == email).cloned()
                .ok_or_else(|| DomainError::NotFound(email.to_string()))
        }
        async fn find_all(&self) -> Result<Vec<User>, DomainError> {
            let users = self.users.lock().unwrap();
            Ok(users.clone())
        }
        async fn update(&self, user: &User) -> Result<User, DomainError> {
            let mut users = self.users.lock().unwrap();
            if let Some(pos) = users.iter().position(|u| u.id == user.id) {
                users[pos] = user.clone();
                Ok(user.clone())
            } else {
                Err(DomainError::NotFound(user.id.clone()))
            }
        }
        async fn delete(&self, id: &str) -> Result<(), DomainError> {
            let mut users = self.users.lock().unwrap();
            let pos = users.iter().position(|u| u.id == id)
                .ok_or_else(|| DomainError::NotFound(id.to_string()))?;
            users.remove(pos);
            Ok(())
        }
        async fn count(&self) -> Result<u64, DomainError> {
            let users = self.users.lock().unwrap();
            Ok(users.len() as u64)
        }
    }

    Arc::new(InMemoryUserRepo {
        users: Arc::new(Mutex::new(vec![])),
    })
}
