use chrono::{Duration, Utc};
use jsonwebtoken::{decode, encode, DecodingKey, EncodingKey, Header, Validation};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::domain::errors::DomainError;

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct JwtClaims {
    pub sub: String, // user_id
    pub email: String,
    pub name: String,
    pub role: String,
    pub exp: usize,  // expiration timestamp
    pub iat: usize,  // issued at
    pub jti: String, // JWT ID (unique token identifier)
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct TokenPair {
    pub access_token: String,
    pub refresh_token: String,
    pub access_expires_at: chrono::DateTime<Utc>,
    pub refresh_expires_at: chrono::DateTime<Utc>,
}

#[derive(Clone)]
pub struct JwtService {
    secret: String,
    access_expiration_secs: i64,
    refresh_expiration_secs: i64,
}

impl JwtService {
    pub fn new(secret: String, access_expiration_secs: i64, refresh_expiration_secs: i64) -> Self {
        Self {
            secret,
            access_expiration_secs,
            refresh_expiration_secs,
        }
    }

    pub fn generate_token_pair(
        &self,
        user_id: &str,
        email: &str,
        name: &str,
        role: &str,
    ) -> Result<TokenPair, DomainError> {
        let now = Utc::now();

        let access_exp = now + Duration::seconds(self.access_expiration_secs);
        let refresh_exp = now + Duration::seconds(self.refresh_expiration_secs);

        let access_claims = JwtClaims {
            sub: user_id.to_string(),
            email: email.to_string(),
            name: name.to_string(),
            role: role.to_string(),
            exp: access_exp.timestamp() as usize,
            iat: now.timestamp() as usize,
            jti: Uuid::new_v4().to_string(),
        };

        let refresh_claims = JwtClaims {
            sub: user_id.to_string(),
            email: email.to_string(),
            name: name.to_string(),
            role: role.to_string(),
            exp: refresh_exp.timestamp() as usize,
            iat: now.timestamp() as usize,
            jti: Uuid::new_v4().to_string(),
        };

        let access_token = encode(
            &Header::default(),
            &access_claims,
            &EncodingKey::from_secret(self.secret.as_bytes()),
        )
        .map_err(|e| DomainError::InvalidToken(format!("Failed to create access token: {}", e)))?;

        let refresh_token = encode(
            &Header::default(),
            &refresh_claims,
            &EncodingKey::from_secret(self.secret.as_bytes()),
        )
        .map_err(|e| DomainError::InvalidToken(format!("Failed to create refresh token: {}", e)))?;

        Ok(TokenPair {
            access_token,
            refresh_token,
            access_expires_at: access_exp,
            refresh_expires_at: refresh_exp,
        })
    }

    pub fn validate_token(&self, token: &str) -> Result<JwtClaims, DomainError> {
        let token_data = decode::<JwtClaims>(
            token,
            &DecodingKey::from_secret(self.secret.as_bytes()),
            &Validation::default(),
        )
        .map_err(|e| match e.kind() {
            jsonwebtoken::errors::ErrorKind::ExpiredSignature => DomainError::TokenExpired,
            _ => DomainError::InvalidToken(format!("Invalid token: {}", e)),
        })?;

        Ok(token_data.claims)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_generate_and_validate_token() {
        let jwt_service = JwtService::new(
            "test-secret".to_string(),
            900,    // 15 min
            604800, // 7 days
        );

        let pair = jwt_service
            .generate_token_pair("user-1", "test@example.com", "Test User", "admin")
            .unwrap();

        assert!(!pair.access_token.is_empty());
        assert!(!pair.refresh_token.is_empty());

        let claims = jwt_service.validate_token(&pair.access_token).unwrap();
        assert_eq!(claims.sub, "user-1");
        assert_eq!(claims.email, "test@example.com");
        assert_eq!(claims.name, "Test User");
        assert_eq!(claims.role, "admin");
    }

    #[test]
    fn test_validate_invalid_token() {
        let jwt_service = JwtService::new("test-secret".to_string(), 900, 604800);

        let result = jwt_service.validate_token("invalid-token");
        assert!(result.is_err());
    }
}
