use jsonwebtoken::{decode, DecodingKey, Validation};
use serde::{Deserialize, Serialize};

use crate::domain::errors::S3Error;

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct JwtClaims {
    pub sub: String, // user_id
    pub email: String,
    pub name: String,
    pub role: String,
    pub exp: usize,  // expiration timestamp
    pub iat: usize,  // issued at
    pub jti: String, // JWT ID
}

#[derive(Clone)]
pub struct JwtService {
    secret: String,
}

impl JwtService {
    pub fn new(secret: String) -> Self {
        Self { secret }
    }

    pub fn validate_token(&self, token: &str) -> Result<JwtClaims, S3Error> {
        let token_data = decode::<JwtClaims>(
            token,
            &DecodingKey::from_secret(self.secret.as_bytes()),
            &Validation::default(),
        )
        .map_err(|e| match e.kind() {
            jsonwebtoken::errors::ErrorKind::ExpiredSignature => {
                S3Error::Unauthorized("Token has expired".to_string())
            }
            _ => S3Error::Unauthorized(format!("Invalid token: {}", e)),
        })?;

        Ok(token_data.claims)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_validate_invalid_token() {
        let jwt_service = JwtService::new("test-secret".to_string());
        let result = jwt_service.validate_token("invalid-token");
        assert!(result.is_err());
    }
}
