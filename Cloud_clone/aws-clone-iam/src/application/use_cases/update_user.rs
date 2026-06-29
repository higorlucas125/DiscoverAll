use std::sync::Arc;

use crate::application::ports::user_repository::UserRepository;
use crate::domain::entities::User;
use crate::domain::errors::DomainError;
use crate::domain::value_objects::{Name, UserRole};

#[derive(Clone)]
pub struct UpdateUserUseCase {
    user_repository: Arc<dyn UserRepository>,
}

impl UpdateUserUseCase {
    pub fn new(user_repository: Arc<dyn UserRepository>) -> Self {
        Self { user_repository }
    }

    pub async fn execute(
        &self,
        id: &str,
        name: Option<&str>,
        role: Option<&str>,
    ) -> Result<User, DomainError> {
        let mut user = self.user_repository.find_by_id(id).await?;

        if let Some(name_str) = name {
            let validated_name = Name::new(name_str)?;
            user.name = validated_name.into_inner();
        }

        if let Some(role_str) = role {
            let validated_role = UserRole::from_str(role_str)?;
            user.role = validated_role.as_str().to_string();
        }

        user.updated_at = chrono::Utc::now().to_rfc3339();

        self.user_repository.update(&user).await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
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
        async fn update(&self, user: &User) -> Result<User, DomainError> {
            let mut users = self.users.lock().unwrap();
            if let Some(pos) = users.iter().position(|u| u.id == user.id) {
                users[pos] = user.clone();
                Ok(user.clone())
            } else {
                Err(DomainError::NotFound(user.id.clone()))
            }
        }
        async fn delete(&self, _id: &str) -> Result<(), DomainError> {
            Ok(())
        }
        async fn count(&self) -> Result<u64, DomainError> {
            let users = self.users.lock().unwrap();
            Ok(users.len() as u64)
        }
    }

    #[tokio::test]
    async fn test_update_user_name() {
        let user = User {
            id: "1".to_string(),
            name: "John".to_string(),
            email: "john@example.com".to_string(),
            password_hash: "hash".to_string(),
            role: "user".to_string(),
            created_at: "2024-01-01T00:00:00Z".to_string(),
            updated_at: "2024-01-01T00:00:00Z".to_string(),
        };
        let repo = MockUserRepo {
            users: Arc::new(std::sync::Mutex::new(vec![user])),
        };
        let use_case = UpdateUserUseCase::new(Arc::new(repo));

        let result = use_case.execute("1", Some("John Updated"), None).await;
        assert!(result.is_ok());
        assert_eq!(result.unwrap().name, "John Updated");
    }

    #[tokio::test]
    async fn test_update_user_not_found() {
        let repo = MockUserRepo {
            users: Arc::new(std::sync::Mutex::new(vec![])),
        };
        let use_case = UpdateUserUseCase::new(Arc::new(repo));

        let result = use_case.execute("nonexistent", Some("Name"), None).await;
        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), DomainError::NotFound(_)));
    }
}
