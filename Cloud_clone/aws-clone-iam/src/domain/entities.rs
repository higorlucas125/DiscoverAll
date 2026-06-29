use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::value_objects::{Email, Name, UserRole};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct User {
    pub id: String,
    pub name: String,
    pub email: String,
    pub password_hash: String,
    pub role: String,
    pub created_at: String,
    pub updated_at: String,
}

impl User {
    pub fn new(name: Name, email: Email, password_hash: String) -> Self {
        let now = Utc::now().to_rfc3339();
        Self {
            id: Uuid::new_v4().to_string(),
            name: name.into_inner(),
            email: email.into_inner(),
            password_hash,
            role: "user".to_string(),
            created_at: now.clone(),
            updated_at: now,
        }
    }

    pub fn new_with_role(name: Name, email: Email, password_hash: String, role: UserRole) -> Self {
        let now = Utc::now().to_rfc3339();
        Self {
            id: Uuid::new_v4().to_string(),
            name: name.into_inner(),
            email: email.into_inner(),
            password_hash,
            role: role.as_str().to_string(),
            created_at: now.clone(),
            updated_at: now,
        }
    }

    pub fn is_admin(&self) -> bool {
        self.role == "admin"
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Session {
    pub user_id: String,
    pub access_token: String,
    pub refresh_token: String,
    pub access_expires_at: DateTime<Utc>,
    pub refresh_expires_at: DateTime<Utc>,
    pub created_at: DateTime<Utc>,
}

impl Session {
    pub fn new(
        user_id: String,
        access_token: String,
        refresh_token: String,
        access_expires_at: DateTime<Utc>,
        refresh_expires_at: DateTime<Utc>,
    ) -> Self {
        Self {
            user_id,
            access_token,
            refresh_token,
            access_expires_at,
            refresh_expires_at,
            created_at: Utc::now(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::value_objects::{Email, Name, Password};

    #[test]
    fn test_user_new() {
        let name = Name::new("John Doe").unwrap();
        let email = Email::new("john@example.com").unwrap();
        let pwd = Password::new("password123").unwrap();
        let user = User::new(name, email, pwd.into_inner());

        assert_eq!(user.name, "John Doe");
        assert_eq!(user.email, "john@example.com");
        assert_eq!(user.role, "user");
        assert!(!user.id.is_empty());
    }

    #[test]
    fn test_user_new_with_admin_role() {
        let name = Name::new("Admin").unwrap();
        let email = Email::new("admin@example.com").unwrap();
        let pwd = Password::new("password123").unwrap();
        let user = User::new_with_role(name, email, pwd.into_inner(), UserRole::Admin);

        assert_eq!(user.role, "admin");
        assert!(user.is_admin());
    }

    #[test]
    fn test_user_is_not_admin() {
        let name = Name::new("User").unwrap();
        let email = Email::new("user@example.com").unwrap();
        let pwd = Password::new("password123").unwrap();
        let user = User::new(name, email, pwd.into_inner());

        assert!(!user.is_admin());
    }

    #[test]
    fn test_session_new() {
        let now = Utc::now();
        let later = now + chrono::Duration::hours(1);
        let session = Session::new(
            "user-id".to_string(),
            "access-token".to_string(),
            "refresh-token".to_string(),
            later,
            later,
        );

        assert_eq!(session.user_id, "user-id");
        assert_eq!(session.access_token, "access-token");
        assert_eq!(session.refresh_token, "refresh-token");
    }
}
