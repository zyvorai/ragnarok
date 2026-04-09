use crate::error::{AppError, Result};
use crate::models::{LoginResponse, Role, User};
use chrono::{Duration, Utc};
use jsonwebtoken::{decode, encode, DecodingKey, EncodingKey, Header, Validation};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;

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
    id: String,
    password_hash: String,
    email: String,
    role: Role,
}

pub struct AuthService {
    jwt_secret: String,
    jwt_expiry: i64,
    users: Arc<RwLock<HashMap<String, UserRecord>>>,
}

impl AuthService {
    pub fn new(jwt_secret: String, jwt_expiry: i64) -> Self {
        Self {
            jwt_secret,
            jwt_expiry,
            users: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    /// Initialize users from environment variables.
    /// Format: KUBEVM_USERS="username:bcrypt_hash:email:role,..."
    /// Falls back to KUBEVM_ADMIN_PASSWORD_HASH for single-admin setup.
    pub async fn load_users_from_env(&self) -> Result<()> {
        let mut users = self.users.write().await;

        if let Ok(users_csv) = std::env::var("KUBEVM_USERS") {
            for entry in users_csv.split(',') {
                let parts: Vec<&str> = entry.trim().split(':').collect();
                if parts.len() < 4 {
                    tracing::warn!(
                        "Skipping malformed KUBEVM_USERS entry (expected user:hash:email:role)"
                    );
                    continue;
                }
                let role = match parts[3] {
                    "Admin" | "admin" => Role::Admin,
                    "Developer" | "developer" => Role::Developer,
                    _ => Role::Viewer,
                };
                users.insert(
                    parts[0].to_string(),
                    UserRecord {
                        id: uuid::Uuid::new_v4().to_string(),
                        password_hash: parts[1].to_string(),
                        email: parts[2].to_string(),
                        role,
                    },
                );
            }
            tracing::info!("Loaded {} users from KUBEVM_USERS", users.len());
        } else if let Ok(hash) = std::env::var("KUBEVM_ADMIN_PASSWORD_HASH") {
            // Simple single-admin setup
            users.insert(
                "admin".to_string(),
                UserRecord {
                    id: uuid::Uuid::new_v4().to_string(),
                    password_hash: hash,
                    email: "admin@kubevm-studio.local".to_string(),
                    role: Role::Admin,
                },
            );
            tracing::info!("Loaded admin user from KUBEVM_ADMIN_PASSWORD_HASH");
        } else {
            tracing::warn!(
                "No user credentials configured. Set KUBEVM_USERS or KUBEVM_ADMIN_PASSWORD_HASH. \
                 Authentication will reject all logins."
            );
        }

        Ok(())
    }

    pub fn generate_token(&self, user: &User) -> Result<String> {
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
        Ok(token)
    }

    pub fn validate_token(&self, token: &str) -> Result<Claims> {
        let result = decode::<Claims>(
            token,
            &DecodingKey::from_secret(self.jwt_secret.as_bytes()),
            &Validation::default(),
        )
        .map(|data| data.claims)
        .map_err(|e| {
            tracing::warn!("Token validation failed: {}", e);
            AppError::AuthError("Invalid or expired token".to_string())
        })?;
        Ok(result)
    }

    pub fn generate_refresh_token(&self, user: &User) -> Result<String> {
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
        Ok(token)
    }

    pub async fn authenticate(&self, username: &str, password: &str) -> Result<LoginResponse> {
        let users = self.users.read().await;
        let record = users.get(username);

        // Constant-time-ish: always run bcrypt to prevent timing-based username enumeration
        let valid = match record {
            Some(rec) => bcrypt::verify(password, &rec.password_hash).unwrap_or(false),
            None => {
                let _ = bcrypt::verify(
                    password,
                    "$2b$12$000000000000000000000uGBylt/bJEqHOGHFNzPMa6bezOI8MXGG",
                );
                false
            }
        };

        if !valid {
            return Err(AppError::AuthError("Invalid credentials".to_string()));
        }

        let rec = record
            .ok_or_else(|| AppError::Internal("authentication state inconsistency".to_string()))?;
        let user = User {
            id: rec.id.clone(),
            username: username.to_string(),
            email: rec.email.clone(),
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
        let claims = self.validate_token(refresh_token)?;

        if claims.token_type != "refresh" {
            return Err(AppError::AuthError(
                "Invalid token type for refresh".to_string(),
            ));
        }

        // Look up the original user record to preserve email
        let users = self.users.read().await;
        let email = users
            .get(&claims.username)
            .map(|rec| rec.email.clone())
            .unwrap_or_else(|| format!("{}@kubevm-studio.local", claims.username));

        let user = User {
            id: claims.sub.clone(),
            username: claims.username.clone(),
            email,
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
