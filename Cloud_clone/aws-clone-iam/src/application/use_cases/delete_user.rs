use std::sync::Arc;

use crate::application::ports::user_repository::UserRepository;
use crate::domain::errors::DomainError;

#[derive(Clone)]
pub struct DeleteUserUseCase {
    user_repository: Arc<dyn UserRepository>,
}

impl DeleteUserUseCase {
    pub fn new(user_repository: Arc<dyn UserRepository>) -> Self {
        Self { user_repository }
    }

    pub async fn execute(&self, id: &str) -> Result<(), DomainError> {
        // Verify user exists first
        self.user_repository.find_by_id(id).await?;
        self.user_repository.delete(id).await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::entities::User;
    use async_trait::async_trait;
    use std::sync::Arc;

    #[derive(Clone)]
    struct MockUserRepo {
        users: Arc<std::sync::Mutex<Vec<User>>>,
    }

    #[async_trait]
    impl UserRepository for MockUserRepo {
        async fn create(&self, _user: &User) -> Result<User, DomainError> {
            Err(DomainError::NotFound("not implemented".to_string()))
        }
        async fn find_by_id(&self, id: &str) -> Result<User, DomainError> {
            let users = self.users.lock().unwrap();
            users
                .iter()
                .find(|u| u.id == id)
                .cloned()
                .ok_or_else(|| DomainError::NotFound(id.to_string()))
        }
        async fn find_by_email(&self, _email: &str) -> Result<User, DomainError> {
            Err(DomainError::NotFound("not found".to_string()))
        }
        async fn find_all(&self) -> Result<Vec<User>, DomainError> {
            let users = self.users.lock().unwrap();
            Ok(users.clone())
        }
        async fn update(&self, _user: &User) -> Result<User, DomainError> {
            Err(DomainError::NotFound("not found".to_string()))
        }
        async fn delete(&self, id: &str) -> Result<(), DomainError> {
            let mut users = self.users.lock().unwrap();
            let pos = users
                .iter()
                .position(|u| u.id == id)
                .ok_or_else(|| DomainError::NotFound(id.to_string()))?;
            users.remove(pos);
            Ok(())
        }
        async fn count(&self) -> Result<u64, DomainError> {
            let users = self.users.lock().unwrap();
            Ok(users.len() as u64)
        }
    }

    #[tokio::test]
    async fn test_delete_user_success() {
        let user = User {
            id: "1".to_string(),
            name: "John".to_string(),
            email: "john@example.com".to_string(),
            password_hash: "hash".to_string(),
            role: "user".to_string(),
            created_at: "".to_string(),
            updated_at: "".to_string(),
        };
        let repo = MockUserRepo {
            users: Arc::new(std::sync::Mutex::new(vec![user])),
        };
        let use_case = DeleteUserUseCase::new(Arc::new(repo));

        let result = use_case.execute("1").await;
        assert!(result.is_ok());
    }

    #[tokio::test]
    async fn test_delete_user_not_found() {
        let repo = MockUserRepo {
            users: Arc::new(std::sync::Mutex::new(vec![])),
        };
        let use_case = DeleteUserUseCase::new(Arc::new(repo));

        let result = use_case.execute("nonexistent").await;
        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), DomainError::NotFound(_)));
    }
}
