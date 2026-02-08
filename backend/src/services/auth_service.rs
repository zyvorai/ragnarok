use crate::error::{AppError, Result};
use crate::models::{User, Role, LoginResponse};
use jsonwebtoken::{encode, decode, Header, Validation, EncodingKey, DecodingKey};
use serde::{Deserialize, Serialize};
use chrono::{Utc, Duration};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Claims {
    pub sub: String,
    pub exp: i64,
    pub iat: i64,
    pub role: String,
}

pub struct AuthService {
    jwt_secret: String,
    jwt_expiry: i64,
}

impl AuthService {
    pub fn new(jwt_secret: String, jwt_expiry: i64) -> Self {
        Self {
            jwt_secret,
            jwt_expiry,
        }
    }

    pub fn generate_token(&self, user: &User) -> Result<String> {
        let now = Utc::now();
        let exp = now + Duration::seconds(self.jwt_expiry);

        let claims = Claims {
            sub: user.id.clone(),
            exp: exp.timestamp(),
            iat: now.timestamp(),
            role: format!("{:?}", user.role),
        };

        encode(
            &Header::default(),
            &claims,
            &EncodingKey::from_secret(self.jwt_secret.as_bytes()),
        )
        .map_err(|e| AppError::AuthError(format!("Failed to generate token: {}", e)))
    }

    pub fn validate_token(&self, token: &str) -> Result<Claims> {
        decode::<Claims>(
            token,
            &DecodingKey::from_secret(self.jwt_secret.as_bytes()),
            &Validation::default(),
        )
        .map(|data| data.claims)
        .map_err(|e| AppError::AuthError(format!("Invalid token: {}", e)))
    }

    pub fn generate_refresh_token(&self, user: &User) -> Result<String> {
        // Refresh token lasts longer (e.g., 7 days)
        let now = Utc::now();
        let exp = now + Duration::days(7);

        let claims = Claims {
            sub: user.id.clone(),
            exp: exp.timestamp(),
            iat: now.timestamp(),
            role: format!("{:?}", user.role),
        };

        encode(
            &Header::default(),
            &claims,
            &EncodingKey::from_secret(self.jwt_secret.as_bytes()),
        )
        .map_err(|e| AppError::AuthError(format!("Failed to generate refresh token: {}", e)))
    }

    pub async fn authenticate(&self, username: &str, password: &str) -> Result<LoginResponse> {
        // TODO: Implement actual authentication against database
        // For now, accept any username/password for development

        let user = User {
            id: uuid::Uuid::new_v4().to_string(),
            username: username.to_string(),
            email: format!("{}@example.com", username),
            role: Role::Admin,
            created_at: Utc::now(),
        };

        let token = self.generate_token(&user)?;
        let refresh_token = self.generate_refresh_token(&user)?;

        Ok(LoginResponse {
            token,
            refresh_token,
            user,
        })
    }
}
