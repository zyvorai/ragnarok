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
        // Simple authentication for development/demo
        // In production, this should:
        // 1. Query database for user by username
        // 2. Verify password hash using bcrypt
        // 3. Or integrate with LDAP/OIDC/OAuth2

        // For now, use a simple check with default credentials
        let (user, role) = match username {
            "admin" if password == "admin" => (
                "admin",
                Role::Admin,
            ),
            "developer" if password == "developer" => (
                "developer",
                Role::Developer,
            ),
            "viewer" if password == "viewer" => (
                "viewer",
                Role::Viewer,
            ),
            // Accept any other username/password for demo purposes
            _ => (username, Role::Viewer),
        };

        let user = User {
            id: uuid::Uuid::new_v4().to_string(),
            username: user.to_string(),
            email: format!("{}@kubevm-studio.local", user),
            role,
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

    pub async fn refresh(&self, refresh_token: &str) -> Result<String> {
        // Validate the refresh token
        let claims = self.validate_token(refresh_token)?;

        // In production, check if refresh token is revoked/blacklisted
        // For now, just create a new access token

        let user = User {
            id: claims.sub.clone(),
            username: "refreshed-user".to_string(),
            email: "user@kubevm-studio.local".to_string(),
            role: match claims.role.as_str() {
                "Admin" => Role::Admin,
                "Developer" => Role::Developer,
                _ => Role::Viewer,
            },
            created_at: Utc::now(),
        };

        self.generate_token(&user)
    }
}
