use std::sync::Arc;

use crate::application::ports::user_repository::UserRepository;
use crate::domain::entities::User;
use crate::domain::errors::DomainError;

#[derive(Clone)]
pub struct LoginUserUseCase {
    user_repository: Arc<dyn UserRepository>,
}

impl LoginUserUseCase {
    pub fn new(user_repository: Arc<dyn UserRepository>) -> Self {
        Self { user_repository }
    }

    pub async fn execute(&self, email: &str, password: &str) -> Result<User, DomainError> {
        let user = self
            .user_repository
            .find_by_email(email)
            .await
            .map_err(|_| DomainError::InvalidCredentials)?;

        let valid = bcrypt::verify(password, &user.password_hash).unwrap_or(false);
        if !valid {
            return Err(DomainError::InvalidCredentials);
        }

        Ok(user)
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
        async fn find_by_id(&self, id: &str) -> Result<User, DomainError> {
            self.users
                .iter()
                .find(|u| u.id == id)
                .cloned()
                .ok_or_else(|| DomainError::NotFound("not found".to_string()))
        }
        async fn find_by_email(&self, email: &str) -> Result<User, DomainError> {
            self.users
                .iter()
                .find(|u| u.email == email)
                .cloned()
                .ok_or_else(|| DomainError::NotFound("not found".to_string()))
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

    fn make_test_user() -> User {
        let hash = bcrypt::hash("password123", 4).unwrap();
        User {
            id: "1".to_string(),
            name: "John".to_string(),
            email: "john@example.com".to_string(),
            password_hash: hash,
            role: "user".to_string(),
            created_at: "2024-01-01T00:00:00Z".to_string(),
            updated_at: "2024-01-01T00:00:00Z".to_string(),
        }
    }

    #[tokio::test]
    async fn test_login_success() {
        let user = make_test_user();
        let repo = MockUserRepo { users: vec![user] };
        let use_case = LoginUserUseCase::new(Arc::new(repo));

        let result = use_case.execute("john@example.com", "password123").await;
        assert!(result.is_ok());
    }

    #[tokio::test]
    async fn test_login_wrong_password() {
        let user = make_test_user();
        let repo = MockUserRepo { users: vec![user] };
        let use_case = LoginUserUseCase::new(Arc::new(repo));

        let result = use_case.execute("john@example.com", "wrongpassword").await;
        assert!(result.is_err());
        assert!(matches!(
            result.unwrap_err(),
            DomainError::InvalidCredentials
        ));
    }

    #[tokio::test]
    async fn test_login_user_not_found() {
        let repo = MockUserRepo { users: vec![] };
        let use_case = LoginUserUseCase::new(Arc::new(repo));

        let result = use_case
            .execute("nonexistent@example.com", "password123")
            .await;
        assert!(result.is_err());
        assert!(matches!(
            result.unwrap_err(),
            DomainError::InvalidCredentials
        ));
    }
}
