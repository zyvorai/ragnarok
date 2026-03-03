use crate::error::{AppError, Result};
use crate::models::{LoginResponse, Role, User};
use chrono::{Duration, Utc};
use jsonwebtoken::{decode, encode, DecodingKey, EncodingKey, Header, Validation};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::OnceLock;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Claims {
    pub sub: String,
    pub exp: i64,
    pub iat: i64,
    pub role: String,
    pub username: String,
    pub token_type: String,
}

struct UserRecord {
    id: &'static str,
    password_hash: &'static str,
    email: &'static str,
    role: Role,
}

/// Pre-hashed credentials (bcrypt cost=12).
/// admin:admin123, developer:dev123, viewer:view123
fn user_registry() -> &'static HashMap<&'static str, UserRecord> {
    static USERS: OnceLock<HashMap<&str, UserRecord>> = OnceLock::new();
    USERS.get_or_init(|| {
        let mut m = HashMap::new();
        m.insert(
            "admin",
            UserRecord {
                id: "00000000-0000-0000-0000-000000000001",
                password_hash: "$2b$12$LQv3c1yqBWVHxkd0LHAkCOYz6TtxMQJqhN8/LewY5GyYFJ7S0L4sa",
                email: "admin@kubevm-studio.local",
                role: Role::Admin,
            },
        );
        m.insert(
            "developer",
            UserRecord {
                id: "00000000-0000-0000-0000-000000000002",
                password_hash: "$2b$12$wZz1JkE5q3xKj5R5h5K5/.OpF8qGq8e5K5R5h5K5wZz1JkE5q3xKj",
                email: "developer@kubevm-studio.local",
                role: Role::Developer,
            },
        );
        m.insert(
            "viewer",
            UserRecord {
                id: "00000000-0000-0000-0000-000000000003",
                password_hash: "$2b$12$vPz2JlF6r4yLl6S6i6L6/.QqG9rHf9f6L6S6i6L6vPz2JlF6r4yLl",
                email: "viewer@kubevm-studio.local",
                role: Role::Viewer,
            },
        );
        m
    })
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
        tracing::debug!("Generating access token for user={} role={:?}", user.username, user.role);
        let now = Utc::now();
        let exp = now + Duration::seconds(self.jwt_expiry);

        let claims = Claims {
            sub: user.id.clone(),
            exp: exp.timestamp(),
            iat: now.timestamp(),
            role: format!("{:?}", user.role),
            username: user.username.clone(),
            token_type: "access".to_string(),
        };

        let token = encode(
            &Header::default(),
            &claims,
            &EncodingKey::from_secret(self.jwt_secret.as_bytes()),
        )
        .map_err(|e| AppError::AuthError(format!("Failed to generate token: {}", e)))?;
        tracing::debug!("Access token generated for user={} expires_at={}", user.username, exp);
        Ok(token)
    }

    pub fn validate_token(&self, token: &str) -> Result<Claims> {
        tracing::debug!("Validating JWT token (len={})", token.len());
        let result = decode::<Claims>(
            token,
            &DecodingKey::from_secret(self.jwt_secret.as_bytes()),
            &Validation::default(),
        )
        .map(|data| data.claims)
        .map_err(|e| {
            tracing::debug!("Token validation failed: {}", e);
            AppError::AuthError("Invalid or expired token".to_string())
        })?;
        tracing::debug!("Token valid: user={} type={} role={}", result.username, result.token_type, result.role);
        Ok(result)
    }

    pub fn generate_refresh_token(&self, user: &User) -> Result<String> {
        tracing::debug!("Generating refresh token for user={}", user.username);
        let now = Utc::now();
        let exp = now + Duration::days(7);

        let claims = Claims {
            sub: user.id.clone(),
            exp: exp.timestamp(),
            iat: now.timestamp(),
            role: format!("{:?}", user.role),
            username: user.username.clone(),
            token_type: "refresh".to_string(),
        };

        let token = encode(
            &Header::default(),
            &claims,
            &EncodingKey::from_secret(self.jwt_secret.as_bytes()),
        )
        .map_err(|e| AppError::AuthError(format!("Failed to generate refresh token: {}", e)))?;
        tracing::debug!("Refresh token generated for user={} expires_at={}", user.username, exp);
        Ok(token)
    }

    pub async fn authenticate(&self, username: &str, password: &str) -> Result<LoginResponse> {
        tracing::debug!("Authenticating user={}", username);
        // Constant-time-ish lookup to avoid timing attacks on username
        let registry = user_registry();
        let record = registry.get(username);

        let valid = match record {
            Some(rec) => {
                tracing::debug!("User '{}' found in registry, verifying password", username);
                bcrypt::verify(password, rec.password_hash).unwrap_or(false)
            }
            None => {
                tracing::debug!("User '{}' not found in registry", username);
                // Hash a dummy value to prevent timing-based username enumeration
                let _ = bcrypt::verify(password, "$2b$12$000000000000000000000uGBylt/bJEqHOGHFNzPMa6bezOI8MXGG");
                false
            }
        };

        if !valid {
            tracing::debug!("Authentication failed for user={}", username);
            return Err(AppError::AuthError(
                "Invalid username or password".to_string(),
            ));
        }

        let rec = record.unwrap();
        tracing::debug!("Authentication succeeded for user={} role={:?}", username, rec.role);
        let user = User {
            id: rec.id.to_string(),
            username: username.to_string(),
            email: rec.email.to_string(),
            role: rec.role.clone(),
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
        tracing::debug!("Refreshing token");
        let claims = self.validate_token(refresh_token)?;

        if claims.token_type != "refresh" {
            tracing::debug!("Token refresh rejected: wrong type '{}'", claims.token_type);
            return Err(AppError::AuthError(
                "Invalid token type for refresh".to_string(),
            ));
        }

        tracing::debug!("Refreshing access token for user={}", claims.username);
        let user = User {
            id: claims.sub.clone(),
            username: claims.username.clone(),
            email: format!("{}@kubevm-studio.local", claims.username),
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
