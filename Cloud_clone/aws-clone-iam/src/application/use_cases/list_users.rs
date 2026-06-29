use std::sync::Arc;

use crate::application::ports::user_repository::UserRepository;
use crate::domain::entities::User;
use crate::domain::errors::DomainError;

#[derive(Clone)]
pub struct ListUsersUseCase {
    user_repository: Arc<dyn UserRepository>,
}

impl ListUsersUseCase {
    pub fn new(user_repository: Arc<dyn UserRepository>) -> Self {
        Self { user_repository }
    }

    pub async fn execute(&self) -> Result<Vec<User>, DomainError> {
        self.user_repository.find_all().await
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
        async fn find_by_id(&self, _id: &str) -> Result<User, DomainError> {
            Err(DomainError::NotFound("not found".to_string()))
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
    async fn test_list_users_empty() {
        let repo = MockUserRepo { users: vec![] };
        let use_case = ListUsersUseCase::new(Arc::new(repo));

        let result = use_case.execute().await;
        assert!(result.is_ok());
        assert!(result.unwrap().is_empty());
    }

    #[tokio::test]
    async fn test_list_users_with_data() {
        let users = vec![
            User {
                id: "1".to_string(),
                name: "John".to_string(),
                email: "john@example.com".to_string(),
                password_hash: "hash".to_string(),
                role: "user".to_string(),
                created_at: "".to_string(),
                updated_at: "".to_string(),
            },
            User {
                id: "2".to_string(),
                name: "Jane".to_string(),
                email: "jane@example.com".to_string(),
                password_hash: "hash".to_string(),
                role: "admin".to_string(),
                created_at: "".to_string(),
                updated_at: "".to_string(),
            },
        ];
        let repo = MockUserRepo { users };
        let use_case = ListUsersUseCase::new(Arc::new(repo));

        let result = use_case.execute().await;
        assert!(result.is_ok());
        assert_eq!(result.unwrap().len(), 2);
    }
}
