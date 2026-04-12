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
    /// Format: RAGNAROK_USERS="username:bcrypt_hash:email:role,..."
    /// Falls back to RAGNAROK_ADMIN_PASSWORD_HASH for single-admin setup.
    pub async fn load_users_from_env(&self) -> Result<()> {
        let mut users = self.users.write().await;

        if let Ok(users_csv) = std::env::var("RAGNAROK_USERS") {
            for entry in users_csv.split(',') {
                let parts: Vec<&str> = entry.trim().splitn(4, ':').collect();
                if parts.len() != 4 {
                    tracing::warn!(
                        "Skipping malformed RAGNAROK_USERS entry (expected user:hash:email:role)"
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
            tracing::info!("Loaded {} users from RAGNAROK_USERS", users.len());
        } else if let Ok(hash) = std::env::var("RAGNAROK_ADMIN_PASSWORD_HASH") {
            // Simple single-admin setup
            users.insert(
                "admin".to_string(),
                UserRecord {
                    id: uuid::Uuid::new_v4().to_string(),
                    password_hash: hash,
                    email: "admin@ragnarok.local".to_string(),
                    role: Role::Admin,
                },
            );
            tracing::info!("Loaded admin user from RAGNAROK_ADMIN_PASSWORD_HASH");
        } else {
            tracing::warn!(
                "No user credentials configured. Set RAGNAROK_USERS or RAGNAROK_ADMIN_PASSWORD_HASH. \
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

    pub fn validate_access_token(&self, token: &str) -> Result<Claims> {
        let claims = self.decode_token(token)?;
        if claims.token_type != "access" {
            return Err(AppError::AuthError("Invalid token type: expected access token".to_string()));
        }
        Ok(claims)
    }

    fn decode_token(&self, token: &str) -> Result<Claims> {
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
        // Clone data out of the lock so we don't hold it across bcrypt
        let (hash_to_verify, user_data) = {
            let users = self.users.read().await;
            match users.get(username) {
                Some(rec) => (
                    rec.password_hash.clone(),
                    Some((rec.id.clone(), rec.email.clone(), rec.role.clone())),
                ),
                None => (
                    // Dummy hash for timing-safe comparison
                    "$2b$12$000000000000000000000uGBylt/bJEqHOGHFNzPMa6bezOI8MXGG".to_string(),
                    None,
                ),
            }
            // RwLock guard is dropped here
        };

        let password_owned = password.to_string();
        let username_owned = username.to_string();
        let valid = tokio::task::spawn_blocking(move || {
            bcrypt::verify(password_owned, &hash_to_verify).unwrap_or_else(|e| {
                tracing::warn!("bcrypt verification error for user '{}': {}", username_owned, e);
                false
            })
        })
        .await
        .map_err(|e| AppError::Internal(format!("bcrypt task failed: {}", e)))?;

        if !valid {
            return Err(AppError::AuthError("Invalid credentials".to_string()));
        }

        let (id, email, role) = user_data
            .ok_or_else(|| AppError::Internal("authentication state inconsistency".to_string()))?;
        let user = User {
            id,
            username: username.to_string(),
            email,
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
        let claims = self.decode_token(refresh_token)?;

        if claims.token_type != "refresh" {
            return Err(AppError::AuthError(
                "Invalid token type for refresh".to_string(),
            ));
        }

        // Verify user still exists and use their CURRENT role (not stale JWT role)
        let users = self.users.read().await;
        let record = users.get(&claims.username).ok_or_else(|| {
            AppError::AuthError("User no longer exists".to_string())
        })?;
        let email = record.email.clone();
        let current_role = record.role.clone();
        drop(users);

        let user = User {
            id: claims.sub.clone(),
            username: claims.username.clone(),
            email,
            role: current_role,
            // This is the refresh time, not the original user creation time
            created_at: Utc::now(),
        };

        self.generate_token(&user)
    }
}
