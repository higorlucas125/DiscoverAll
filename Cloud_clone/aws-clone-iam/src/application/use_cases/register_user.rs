use std::sync::Arc;

use crate::application::ports::user_repository::UserRepository;
use crate::domain::entities::User;
use crate::domain::errors::DomainError;
use crate::domain::value_objects::{Email, Name, Password, UserRole};

#[derive(Clone)]
pub struct RegisterUserUseCase {
    user_repository: Arc<dyn UserRepository>,
}

impl RegisterUserUseCase {
    pub fn new(user_repository: Arc<dyn UserRepository>) -> Self {
        Self { user_repository }
    }

    pub async fn execute(
        &self,
        name_str: &str,
        email_str: &str,
        password_str: &str,
    ) -> Result<User, DomainError> {
        let name = Name::new(name_str)?;
        let email = Email::new(email_str)?;
        let password = Password::new(password_str)?;

        // Check if user already exists
        if self
            .user_repository
            .find_by_email(email.as_str())
            .await
            .is_ok()
        {
            return Err(DomainError::AlreadyExists(format!(
                "User with email {} already exists",
                email.as_str()
            )));
        }

        // Hash password
        let password_hash = bcrypt::hash(password.as_str(), 12)
            .map_err(|e| DomainError::ValidationError(format!("Failed to hash password: {}", e)))?;

        // First user becomes admin
        let user_count = self.user_repository.count().await.unwrap_or(0);
        let user = if user_count == 0 {
            User::new_with_role(name, email, password_hash, UserRole::Admin)
        } else {
            User::new(name, email, password_hash)
        };

        self.user_repository.create(&user).await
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
        async fn create(&self, user: &User) -> Result<User, DomainError> {
            Ok(user.clone())
        }
        async fn find_by_id(&self, _id: &str) -> Result<User, DomainError> {
            Err(DomainError::NotFound("not found".to_string()))
        }
        async fn find_by_email(&self, email: &str) -> Result<User, DomainError> {
            if self.users.iter().any(|u| u.email == email) {
                Ok(self.users[0].clone())
            } else {
                Err(DomainError::NotFound("not found".to_string()))
            }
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
    async fn test_register_user_success() {
        let repo = MockUserRepo { users: vec![] };
        let use_case = RegisterUserUseCase::new(Arc::new(repo));

        let result = use_case
            .execute("John Doe", "john@example.com", "password123")
            .await;
        assert!(result.is_ok());
        let user = result.unwrap();
        assert_eq!(user.email, "john@example.com");
        assert_eq!(user.name, "John Doe");
        // First user is admin
        assert_eq!(user.role, "admin");
    }

    #[tokio::test]
    async fn test_register_user_duplicate_email() {
        let existing = User {
            id: "1".to_string(),
            name: "Existing".to_string(),
            email: "john@example.com".to_string(),
            password_hash: "hash".to_string(),
            role: "user".to_string(),
            created_at: "2024-01-01T00:00:00Z".to_string(),
            updated_at: "2024-01-01T00:00:00Z".to_string(),
        };
        let repo = MockUserRepo {
            users: vec![existing],
        };
        let use_case = RegisterUserUseCase::new(Arc::new(repo));

        let result = use_case
            .execute("John Doe", "john@example.com", "password123")
            .await;
        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), DomainError::AlreadyExists(_)));
    }

    #[tokio::test]
    async fn test_register_user_invalid_email() {
        let repo = MockUserRepo { users: vec![] };
        let use_case = RegisterUserUseCase::new(Arc::new(repo));

        let result = use_case.execute("John Doe", "invalid", "password123").await;
        assert!(result.is_err());
        assert!(matches!(
            result.unwrap_err(),
            DomainError::ValidationError(_)
        ));
    }

    #[tokio::test]
    async fn test_register_user_short_password() {
        let repo = MockUserRepo { users: vec![] };
        let use_case = RegisterUserUseCase::new(Arc::new(repo));

        let result = use_case
            .execute("John Doe", "john@example.com", "short")
            .await;
        assert!(result.is_err());
        assert!(matches!(
            result.unwrap_err(),
            DomainError::ValidationError(_)
        ));
    }
}
