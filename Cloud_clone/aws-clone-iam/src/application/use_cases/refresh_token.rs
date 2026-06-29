use std::sync::Arc;

use crate::application::ports::user_repository::UserRepository;
use crate::domain::entities::User;
use crate::domain::errors::DomainError;

#[derive(Clone)]
pub struct RefreshTokenUseCase {
    user_repository: Arc<dyn UserRepository>,
}

impl RefreshTokenUseCase {
    pub fn new(user_repository: Arc<dyn UserRepository>) -> Self {
        Self { user_repository }
    }

    pub async fn execute(&self, user_id: &str) -> Result<User, DomainError> {
        self.user_repository.find_by_id(user_id).await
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
        users: Vec<User>,
    }

    #[async_trait]
    impl UserRepository for MockUserRepo {
        async fn create(&self, _user: &User) -> Result<User, DomainError> {
            Err(DomainError::NotFound("not implemented".to_string()))
        }
        async fn find_by_id(&self, id: &str) -> Result<User, DomainError> {
            self.users
                .iter()
                .find(|u| u.id == id)
                .cloned()
                .ok_or_else(|| DomainError::NotFound(id.to_string()))
        }
        async fn find_by_email(&self, _email: &str) -> Result<User, DomainError> {
            Err(DomainError::NotFound("not found".to_string()))
        }
        async fn find_all(&self) -> Result<Vec<User>, DomainError> {
            Ok(self.users.clone())
        }
        async fn update(&self, _user: &User) -> Result<User, DomainError> {
            Err(DomainError::NotFound("not found".to_string()))
        }
        async fn delete(&self, _id: &str) -> Result<(), DomainError> {
            Ok(())
        }
        async fn count(&self) -> Result<u64, DomainError> {
            Ok(self.users.len() as u64)
        }
    }

    #[tokio::test]
    async fn test_refresh_token_user_exists() {
        let user = User {
            id: "1".to_string(),
            name: "John".to_string(),
            email: "john@example.com".to_string(),
            password_hash: "hash".to_string(),
            role: "user".to_string(),
            created_at: "".to_string(),
            updated_at: "".to_string(),
        };
        let repo = MockUserRepo { users: vec![user] };
        let use_case = RefreshTokenUseCase::new(Arc::new(repo));

        let result = use_case.execute("1").await;
        assert!(result.is_ok());
    }

    #[tokio::test]
    async fn test_refresh_token_user_not_found() {
        let repo = MockUserRepo { users: vec![] };
        let use_case = RefreshTokenUseCase::new(Arc::new(repo));

        let result = use_case.execute("nonexistent").await;
        assert!(result.is_err());
    }
}
