// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

use crate::db::DbPool;
use crate::error::{AppError, Result};
use crate::middleware::permissions::{merge_permission_ids, parse_extra_permissions};
use crate::models::{LoginResponse, Role, User};
use chrono::{Duration, Utc};
use jsonwebtoken::{DecodingKey, EncodingKey, Header, Validation, decode, encode};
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
    #[serde(default)]
    pub allowed_namespaces: Vec<String>,
    /// Comma-separated permission IDs granted in addition to role (R3).
    #[serde(default)]
    pub extra_permissions: Vec<String>,
    #[serde(default)]
    pub custom_role_id: Option<String>,
    /// Session id (refresh tokens only).
    #[serde(default)]
    pub jti: Option<String>,
}

struct UserRecord {
    id: String,
    password_hash: String,
    email: String,
    role: Role,
    allowed_namespaces: Vec<String>,
    /// Per-user extras from DB (not including custom role template).
    extra_permissions: Vec<String>,
    custom_role_id: Option<String>,
}

pub struct AuthService {
    jwt_secret: String,
    jwt_expiry: i64,
    users: Arc<RwLock<HashMap<String, UserRecord>>>,
    db: DbPool,
}

impl AuthService {
    pub fn new(jwt_secret: String, jwt_expiry: i64, db: DbPool) -> Self {
        Self {
            jwt_secret,
            jwt_expiry,
            users: Arc::new(RwLock::new(HashMap::new())),
            db,
        }
    }

    /// Initialize users from environment variables and seed them into the database.
    /// Format: RAGNAROK_USERS="username:bcrypt_hash:email:role,..."
    /// Falls back to RAGNAROK_ADMIN_PASSWORD_HASH for single-admin setup.
    pub async fn load_users_from_env(&self) -> Result<()> {
        {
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
                    let id = uuid::Uuid::new_v4().to_string();
                    users.insert(
                        parts[0].to_string(),
                        UserRecord {
                            id: id.clone(),
                            password_hash: parts[1].to_string(),
                            email: parts[2].to_string(),
                            role: role.clone(),
                            allowed_namespaces: vec![],
                            extra_permissions: vec![],
                            custom_role_id: None,
                        },
                    );
                    // Seed into database
                    self.seed_user_to_db(
                        &id,
                        parts[0],
                        parts[1],
                        parts[2],
                        &format!("{:?}", role).to_lowercase(),
                    )
                    .await;
                }
                tracing::info!("Loaded {} users from RAGNAROK_USERS", users.len());
            } else if let Ok(hash) = std::env::var("RAGNAROK_ADMIN_PASSWORD_HASH") {
                let id = uuid::Uuid::new_v4().to_string();
                users.insert(
                    "admin".to_string(),
                    UserRecord {
                        id: id.clone(),
                        password_hash: hash.clone(),
                        email: "admin@ragnarok.local".to_string(),
                        role: Role::Admin,
                        allowed_namespaces: vec![],
                        extra_permissions: vec![],
                        custom_role_id: None,
                    },
                );
                self.seed_user_to_db(&id, "admin", &hash, "admin@ragnarok.local", "admin")
                    .await;
                tracing::info!("Loaded admin user from RAGNAROK_ADMIN_PASSWORD_HASH");
            } else {
                tracing::warn!(
                    "No user credentials configured. Set RAGNAROK_USERS or RAGNAROK_ADMIN_PASSWORD_HASH. \
                 Authentication will reject all logins."
                );
            }
        }

        self.load_users_from_db().await?;
        Ok(())
    }

    /// Merge users from SQLite/Postgres into the in-memory auth cache (API-managed accounts).
    pub async fn load_users_from_db(&self) -> Result<()> {
        let rows = sqlx::query_as::<_, DbUserRow>(
            "SELECT id, username, email, password_hash, role, allowed_namespaces, extra_permissions, custom_role_id FROM users",
        )
        .fetch_all(&self.db)
        .await
        .map_err(|e| AppError::Internal(format!("Failed to load users from database: {}", e)))?;

        let mut users = self.users.write().await;
        for row in rows {
            let role = parse_role(&row.role);
            let allowed = parse_csv_list(&row.allowed_namespaces);
            let extra = parse_extra_permissions(&row.extra_permissions);
            users.insert(
                row.username.clone(),
                UserRecord {
                    id: row.id,
                    password_hash: row.password_hash,
                    email: row.email,
                    role,
                    allowed_namespaces: allowed,
                    extra_permissions: extra,
                    custom_role_id: row.custom_role_id.filter(|s| !s.is_empty()),
                },
            );
        }
        tracing::info!("Loaded {} users from database into auth cache", users.len());
        Ok(())
    }

    async fn custom_role_permissions_csv(&self, role_id: &str) -> Option<String> {
        sqlx::query_scalar::<_, String>("SELECT permissions FROM custom_roles WHERE id = $1")
            .bind(role_id)
            .fetch_optional(&self.db)
            .await
            .ok()
            .flatten()
    }

    /// Effective extras = user extras ∪ custom role template permissions.
    pub async fn merged_extra_permissions(&self, username: &str) -> Vec<String> {
        let users = self.users.read().await;
        let Some(rec) = users.get(username) else {
            return vec![];
        };
        let user_extras = rec.extra_permissions.clone();
        let custom_role_id = rec.custom_role_id.clone();
        drop(users);

        let Some(role_id) = custom_role_id else {
            return user_extras;
        };
        let csv = self
            .custom_role_permissions_csv(&role_id)
            .await
            .unwrap_or_default();
        merge_permission_ids(&user_extras, &csv)
    }

    /// Reload every user assigned to a custom role (after template edit/delete).
    pub async fn reload_users_with_custom_role(&self, custom_role_id: &str) {
        let Ok(rows) =
            sqlx::query_scalar::<_, String>("SELECT username FROM users WHERE custom_role_id = $1")
                .bind(custom_role_id)
                .fetch_all(&self.db)
                .await
        else {
            return;
        };
        for username in rows {
            self.reload_user_from_db(&username).await;
        }
    }

    // Single call site (routes/users.rs); a struct-of-args wrapper would only add
    // indirection for one caller.
    #[allow(clippy::too_many_arguments)]
    pub async fn upsert_memory_user(
        &self,
        username: &str,
        id: &str,
        password_hash: &str,
        email: &str,
        role: Role,
        extra_permissions: Vec<String>,
        allowed_namespaces: Vec<String>,
        custom_role_id: Option<String>,
    ) {
        let mut users = self.users.write().await;
        users.insert(
            username.to_string(),
            UserRecord {
                id: id.to_string(),
                password_hash: password_hash.to_string(),
                email: email.to_string(),
                role,
                allowed_namespaces,
                extra_permissions,
                custom_role_id: custom_role_id.filter(|s| !s.is_empty()),
            },
        );
    }

    pub async fn reload_user_from_db(&self, username: &str) {
        let Ok(row) = sqlx::query_as::<_, DbUserRow>(
            "SELECT id, username, email, password_hash, role, allowed_namespaces, extra_permissions, custom_role_id FROM users WHERE username = $1",
        )
        .bind(username)
        .fetch_optional(&self.db)
        .await
        else {
            return;
        };
        let Some(row) = row else {
            self.remove_memory_user(username).await;
            return;
        };
        let mut users = self.users.write().await;
        users.insert(
            username.to_string(),
            UserRecord {
                id: row.id,
                password_hash: row.password_hash,
                email: row.email,
                role: parse_role(&row.role),
                allowed_namespaces: parse_csv_list(&row.allowed_namespaces),
                extra_permissions: parse_extra_permissions(&row.extra_permissions),
                custom_role_id: row.custom_role_id.filter(|s| !s.is_empty()),
            },
        );
    }

    pub async fn remove_memory_user(&self, username: &str) {
        self.users.write().await.remove(username);
    }

    async fn seed_user_to_db(
        &self,
        id: &str,
        username: &str,
        password_hash: &str,
        email: &str,
        role: &str,
    ) {
        let now = Utc::now().to_rfc3339();
        if let Err(e) = sqlx::query(
            "INSERT INTO users (id, username, email, password_hash, role, created_at, updated_at)
             VALUES ($1, $2, $3, $4, $5, $6, $7) ON CONFLICT DO NOTHING",
        )
        .bind(id)
        .bind(username)
        .bind(email)
        .bind(password_hash)
        .bind(role)
        .bind(&now)
        .bind(&now)
        .execute(&self.db)
        .await
        {
            tracing::error!("Failed to seed user '{}' into database: {}", username, e);
        }
    }

    pub fn generate_token(&self, user: &User) -> Result<String> {
        let now = Utc::now();
        let exp = now + Duration::seconds(self.jwt_expiry);

        let claims = Claims {
            sub: user.id.clone(),
            exp: exp.timestamp(),
            iat: now.timestamp(),
            role: Self::role_claim(&user.role),
            username: user.username.clone(),
            token_type: "access".to_string(),
            allowed_namespaces: user.allowed_namespaces.clone(),
            extra_permissions: user.extra_permissions.clone(),
            custom_role_id: user.custom_role_id.clone(),
            jti: None,
        };

        let token = encode(
            &Header::default(),
            &claims,
            &EncodingKey::from_secret(self.jwt_secret.as_bytes())
                .map_err(|e| AppError::AuthError(format!("Signing key: {e}")))?,
        )
        .map_err(|e| AppError::AuthError(format!("Failed to generate token: {}", e)))?;
        Ok(token)
    }

    fn role_claim(role: &Role) -> String {
        match role {
            Role::Admin => "admin".to_string(),
            Role::Developer => "developer".to_string(),
            Role::Viewer => "viewer".to_string(),
        }
    }

    pub fn validate_access_token(&self, token: &str) -> Result<Claims> {
        let claims = self.decode_token(token)?;
        if claims.token_type != "access" {
            return Err(AppError::AuthError(
                "Invalid token type: expected access token".to_string(),
            ));
        }
        Ok(claims)
    }

    fn decode_token(&self, token: &str) -> Result<Claims> {
        let result = decode::<Claims>(
            token,
            &DecodingKey::from_secret(self.jwt_secret.as_bytes())
                .map_err(|e| AppError::AuthError(format!("Signing key: {e}")))?,
            &Validation::default(),
        )
        .map(|data| data.claims)
        .map_err(|e| {
            tracing::warn!("Token validation failed: {}", e);
            AppError::AuthError("Invalid or expired token".to_string())
        })?;
        Ok(result)
    }

    fn generate_refresh_token(&self, user: &User, session_id: &str) -> Result<String> {
        let now = Utc::now();
        let exp = now + Duration::days(7);

        let claims = Claims {
            sub: user.id.clone(),
            exp: exp.timestamp(),
            iat: now.timestamp(),
            role: Self::role_claim(&user.role),
            username: user.username.clone(),
            token_type: "refresh".to_string(),
            allowed_namespaces: user.allowed_namespaces.clone(),
            extra_permissions: user.extra_permissions.clone(),
            custom_role_id: user.custom_role_id.clone(),
            jti: Some(session_id.to_string()),
        };

        encode(
            &Header::default(),
            &claims,
            &EncodingKey::from_secret(self.jwt_secret.as_bytes())
                .map_err(|e| AppError::AuthError(format!("Signing key: {e}")))?,
        )
        .map_err(|e| AppError::AuthError(format!("Failed to generate refresh token: {}", e)))
    }

    pub async fn issue_login_response(
        &self,
        user: User,
        client_ip: &str,
        user_agent: &str,
    ) -> Result<LoginResponse> {
        let session_id = self
            .create_session(&user.id, &user.username, client_ip, user_agent)
            .await?;
        let token = self.generate_token(&user)?;
        let refresh_token = self.generate_refresh_token(&user, &session_id)?;
        Ok(LoginResponse {
            token,
            refresh_token,
            user,
        })
    }

    /// Issue JWT for an externally authenticated user (LDAP / OIDC provisioning).
    pub async fn issue_login(
        &self,
        username: &str,
        email: String,
        role: Role,
    ) -> Result<LoginResponse> {
        let id = {
            let users = self.users.read().await;
            users
                .get(username)
                .map(|r| r.id.clone())
                .unwrap_or_else(|| uuid::Uuid::new_v4().to_string())
        };

        {
            let mut users = self.users.write().await;
            if !users.contains_key(username) {
                let dummy_hash = bcrypt::hash(
                    format!("external-{}", uuid::Uuid::new_v4()),
                    bcrypt::DEFAULT_COST,
                )
                .unwrap_or_else(|_| "external".to_string());
                users.insert(
                    username.to_string(),
                    UserRecord {
                        id: id.clone(),
                        password_hash: dummy_hash.clone(),
                        email: email.clone(),
                        role: role.clone(),
                        allowed_namespaces: vec![],
                        extra_permissions: vec![],
                        custom_role_id: None,
                    },
                );
                self.seed_user_to_db(
                    &id,
                    username,
                    &dummy_hash,
                    &email,
                    &format!("{:?}", role).to_lowercase(),
                )
                .await;
            }
        }

        let allowed_ns = {
            let users = self.users.read().await;
            users
                .get(username)
                .map(|r| r.allowed_namespaces.clone())
                .unwrap_or_default()
        };
        let custom_role_id = {
            let users = self.users.read().await;
            users.get(username).and_then(|r| r.custom_role_id.clone())
        };

        let user = User {
            id,
            username: username.to_string(),
            email,
            role,
            allowed_namespaces: allowed_ns,
            extra_permissions: self.merged_extra_permissions(username).await,
            custom_role_id,
            created_at: Utc::now(),
        };

        self.issue_login_response(user, "", "").await
    }

    pub async fn authenticate(
        &self,
        username: &str,
        password: &str,
        mfa_code: Option<&str>,
        client_ip: &str,
        user_agent: &str,
    ) -> Result<LoginResponse> {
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
                tracing::warn!(
                    "bcrypt verification error for user '{}': {}",
                    username_owned,
                    e
                );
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

        // Load allowed_namespaces from in-memory record
        let allowed_ns = {
            let users = self.users.read().await;
            users
                .get(username)
                .map(|r| r.allowed_namespaces.clone())
                .unwrap_or_default()
        };

        let user = User {
            id,
            username: username.to_string(),
            email,
            role,
            allowed_namespaces: allowed_ns,
            extra_permissions: self.merged_extra_permissions(username).await,
            custom_role_id: {
                let users = self.users.read().await;
                users.get(username).and_then(|r| r.custom_role_id.clone())
            },
            created_at: Utc::now(),
        };

        let policy_requires_mfa = self.require_mfa_policy().await?;
        let user_mfa_enabled = self.mfa_enabled_for_user(username).await?;
        if policy_requires_mfa && !user_mfa_enabled {
            return Err(AppError::AuthError("mfa_setup_required".to_string()));
        }
        if user_mfa_enabled || policy_requires_mfa {
            let code = mfa_code.unwrap_or("").trim();
            if code.is_empty() {
                return Err(AppError::AuthError("mfa_required".to_string()));
            }
            if !self.verify_mfa_code(username, code).await? {
                return Err(AppError::AuthError("Invalid MFA code".to_string()));
            }
        }

        self.issue_login_response(user, client_ip, user_agent).await
    }

    pub async fn refresh(&self, refresh_token: &str) -> Result<String> {
        let claims = self.decode_token(refresh_token)?;

        if claims.token_type != "refresh" {
            return Err(AppError::AuthError(
                "Invalid token type for refresh".to_string(),
            ));
        }

        if let Some(ref jti) = claims.jti {
            self.assert_session_active(jti).await?;
            self.touch_session(jti).await?;
        }

        // Verify user still exists and use their CURRENT role (not stale JWT role)
        let users = self.users.read().await;
        let record = users
            .get(&claims.username)
            .ok_or_else(|| AppError::AuthError("User no longer exists".to_string()))?;
        let email = record.email.clone();
        let current_role = record.role.clone();
        let allowed_ns = record.allowed_namespaces.clone();
        let custom_role_id = record.custom_role_id.clone();
        let username = claims.username.clone();
        drop(users);

        let user = User {
            id: claims.sub.clone(),
            username: username.clone(),
            email,
            role: current_role,
            allowed_namespaces: allowed_ns,
            extra_permissions: self.merged_extra_permissions(&username).await,
            custom_role_id,
            created_at: Utc::now(),
        };

        self.generate_token(&user)
    }

    /// Authenticate or provision a user after successful OIDC token exchange.
    pub async fn authenticate_oidc_user(
        &self,
        username: &str,
        email: Option<&str>,
        assigned_role: Role,
    ) -> Result<LoginResponse> {
        let email = email
            .filter(|e| !e.is_empty())
            .unwrap_or("oidc@ragnarok.local")
            .to_string();

        let (id, role, allowed_ns) = {
            let users = self.users.read().await;
            if let Some(rec) = users.get(username) {
                (
                    rec.id.clone(),
                    assigned_role.clone(),
                    rec.allowed_namespaces.clone(),
                )
            } else {
                drop(users);
                let id = uuid::Uuid::new_v4().to_string();
                let role = assigned_role.clone();
                let dummy_hash = bcrypt::hash(
                    format!("oidc-{}", uuid::Uuid::new_v4()),
                    bcrypt::DEFAULT_COST,
                )
                .unwrap_or_else(|_| "oidc".to_string());
                {
                    let mut users = self.users.write().await;
                    users.insert(
                        username.to_string(),
                        UserRecord {
                            id: id.clone(),
                            password_hash: dummy_hash.clone(),
                            email: email.clone(),
                            role: role.clone(),
                            allowed_namespaces: vec![],
                            extra_permissions: vec![],
                            custom_role_id: None,
                        },
                    );
                }
                self.seed_user_to_db(&id, username, &dummy_hash, &email, "developer")
                    .await;
                (id, role, vec![])
            }
        };

        let custom_role_id = {
            let users = self.users.read().await;
            users.get(username).and_then(|r| r.custom_role_id.clone())
        };

        let user = User {
            id,
            username: username.to_string(),
            email,
            role,
            allowed_namespaces: allowed_ns,
            extra_permissions: self.merged_extra_permissions(username).await,
            custom_role_id,
            created_at: Utc::now(),
        };

        self.issue_login_response(user, "", "").await
    }

    pub async fn create_session(
        &self,
        user_id: &str,
        username: &str,
        client_ip: &str,
        user_agent: &str,
    ) -> Result<String> {
        let id = uuid::Uuid::new_v4().to_string();
        let now = Utc::now();
        let expires = now + Duration::days(7);
        sqlx::query(
            "INSERT INTO auth_sessions (id, user_id, username, created_at, expires_at, client_ip, user_agent)
             VALUES ($1, $2, $3, $4, $5, $6, $7)",
        )
        .bind(&id)
        .bind(user_id)
        .bind(username)
        .bind(now.to_rfc3339())
        .bind(expires.to_rfc3339())
        .bind(client_ip)
        .bind(user_agent)
        .execute(&self.db)
        .await
        .map_err(|e| AppError::Internal(format!("Failed to create session: {}", e)))?;
        Ok(id)
    }

    pub async fn assert_session_active(&self, session_id: &str) -> Result<()> {
        let row: Option<(Option<String>,)> =
            sqlx::query_as("SELECT revoked_at FROM auth_sessions WHERE id = $1")
                .bind(session_id)
                .fetch_optional(&self.db)
                .await
                .map_err(|e| AppError::Internal(format!("Session lookup failed: {}", e)))?;
        match row {
            Some((None,)) => Ok(()),
            Some((Some(_),)) => Err(AppError::AuthError("Session revoked".to_string())),
            None => Err(AppError::AuthError("Session not found".to_string())),
        }
    }

    pub async fn touch_session(&self, session_id: &str) -> Result<()> {
        let now = Utc::now().to_rfc3339();
        sqlx::query("UPDATE auth_sessions SET last_used_at = $1 WHERE id = $2")
            .bind(&now)
            .bind(session_id)
            .execute(&self.db)
            .await
            .map_err(|e| AppError::Internal(format!("Failed to update session: {}", e)))?;
        Ok(())
    }

    pub async fn list_sessions_for_user(
        &self,
        user_id: &str,
        _username: &str,
    ) -> Result<Vec<SessionRow>> {
        sqlx::query_as::<_, SessionRow>(
            "SELECT id, user_id, username, created_at, expires_at, revoked_at, last_used_at, client_ip
             FROM auth_sessions WHERE user_id = $1 ORDER BY created_at DESC LIMIT 50",
        )
        .bind(user_id)
        .fetch_all(&self.db)
        .await
        .map_err(|e| AppError::Internal(format!("Failed to list sessions: {}", e)))
    }

    pub async fn revoke_session(
        &self,
        session_id: &str,
        user_id: &str,
        username: &str,
        role: &str,
    ) -> Result<()> {
        let row: Option<(String, String)> = sqlx::query_as(
            "SELECT user_id, username FROM auth_sessions WHERE id = $1 AND revoked_at IS NULL",
        )
        .bind(session_id)
        .fetch_optional(&self.db)
        .await
        .map_err(|e| AppError::Internal(format!("Session lookup failed: {}", e)))?;

        let Some((owner_id, _owner_name)) = row else {
            return Err(AppError::NotFound("Session not found".to_string()));
        };

        if owner_id != user_id && !role.eq_ignore_ascii_case("admin") {
            return Err(AppError::Forbidden(
                "Cannot revoke another user's session".to_string(),
            ));
        }

        let now = Utc::now().to_rfc3339();
        sqlx::query("UPDATE auth_sessions SET revoked_at = $1 WHERE id = $2")
            .bind(&now)
            .bind(session_id)
            .execute(&self.db)
            .await
            .map_err(|e| AppError::Internal(format!("Failed to revoke session: {}", e)))?;

        tracing::info!("Session {} revoked by {}", session_id, username);
        Ok(())
    }

    pub async fn revoke_all_sessions(&self, username: &str) -> Result<u64> {
        let now = Utc::now().to_rfc3339();
        let result = sqlx::query(
            "UPDATE auth_sessions SET revoked_at = $1 WHERE username = $2 AND revoked_at IS NULL",
        )
        .bind(&now)
        .bind(username)
        .execute(&self.db)
        .await
        .map_err(|e| AppError::Internal(format!("Failed to revoke sessions: {}", e)))?;
        Ok(result.rows_affected())
    }

    pub async fn user_id_for_username(&self, username: &str) -> Result<String> {
        let id: Option<String> = sqlx::query_scalar("SELECT id FROM users WHERE username = $1")
            .bind(username)
            .fetch_optional(&self.db)
            .await
            .map_err(|e| AppError::Internal(format!("User lookup failed: {}", e)))?;
        id.ok_or_else(|| AppError::NotFound(format!("User '{}' not found", username)))
    }

    pub async fn mfa_enabled_for_user(&self, username: &str) -> Result<bool> {
        let v: Option<i64> =
            sqlx::query_scalar("SELECT mfa_enabled FROM users WHERE username = $1")
                .bind(username)
                .fetch_optional(&self.db)
                .await
                .map_err(|e| AppError::Internal(format!("MFA lookup failed: {}", e)))?;
        Ok(v.unwrap_or(0) != 0)
    }

    pub async fn mfa_secret_for_user(&self, username: &str) -> Result<String> {
        let v: Option<String> =
            sqlx::query_scalar("SELECT mfa_secret FROM users WHERE username = $1")
                .bind(username)
                .fetch_optional(&self.db)
                .await
                .map_err(|e| AppError::Internal(format!("MFA lookup failed: {}", e)))?;
        Ok(v.unwrap_or_default())
    }

    pub async fn set_mfa_secret(&self, username: &str, secret: &str, enabled: bool) -> Result<()> {
        let en = if enabled { 1 } else { 0 };
        sqlx::query(
            "UPDATE users SET mfa_secret = $1, mfa_enabled = $2, updated_at = $3 WHERE username = $4",
        )
        .bind(secret)
        .bind(en)
        .bind(Utc::now().to_rfc3339())
        .bind(username)
        .execute(&self.db)
        .await
        .map_err(|e| AppError::Internal(format!("Failed to update MFA: {}", e)))?;
        Ok(())
    }

    pub async fn set_mfa_enabled(&self, username: &str, enabled: bool) -> Result<()> {
        let en = if enabled { 1 } else { 0 };
        sqlx::query("UPDATE users SET mfa_enabled = $1, updated_at = $2 WHERE username = $3")
            .bind(en)
            .bind(Utc::now().to_rfc3339())
            .bind(username)
            .execute(&self.db)
            .await
            .map_err(|e| AppError::Internal(format!("Failed to enable MFA: {}", e)))?;
        Ok(())
    }

    pub async fn disable_mfa(&self, username: &str) -> Result<()> {
        sqlx::query(
            "UPDATE users SET mfa_enabled = 0, mfa_secret = '', updated_at = $1 WHERE username = $2",
        )
        .bind(Utc::now().to_rfc3339())
        .bind(username)
        .execute(&self.db)
        .await
        .map_err(|e| AppError::Internal(format!("Failed to disable MFA: {}", e)))?;
        self.clear_backup_codes_for_username(username).await?;
        Ok(())
    }

    pub async fn require_mfa_policy(&self) -> Result<bool> {
        crate::services::settings_service::SettingsService::require_mfa_enabled(&self.db).await
    }

    /// Verify TOTP or a one-time backup code.
    pub async fn verify_mfa_code(&self, username: &str, code: &str) -> Result<bool> {
        let secret = self.mfa_secret_for_user(username).await?;
        if !secret.is_empty() && crate::services::mfa_service::verify_totp(&secret, code)? {
            return Ok(true);
        }
        self.consume_backup_code(username, code).await
    }

    pub async fn backup_codes_remaining(&self, username: &str) -> Result<u32> {
        let user_id = self.user_id_for_username(username).await?;
        let count: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM mfa_backup_codes WHERE user_id = $1 AND used_at IS NULL",
        )
        .bind(&user_id)
        .fetch_one(&self.db)
        .await
        .map_err(|e| AppError::Internal(format!("Backup code count failed: {}", e)))?;
        Ok(count as u32)
    }

    /// Generate new backup codes (replaces any unused codes). Returns plaintext codes once.
    pub async fn generate_backup_codes(&self, username: &str) -> Result<Vec<String>> {
        const CHARSET: &[u8] = b"ABCDEFGHJKLMNPQRSTUVWXYZ23456789";
        let user_id = self.user_id_for_username(username).await?;
        self.clear_backup_codes_for_username(username).await?;

        let mut plaintext = Vec::with_capacity(10);
        let now = Utc::now().to_rfc3339();

        for _ in 0..10 {
            let id = uuid::Uuid::new_v4();
            let bytes = *id.as_bytes();
            let raw: String = (0..8)
                .map(|i| CHARSET[(bytes[i % 16] as usize) % CHARSET.len()] as char)
                .collect();
            let hash = bcrypt::hash(&raw, bcrypt::DEFAULT_COST)
                .map_err(|e| AppError::Internal(format!("Backup code hash failed: {}", e)))?;
            let id = uuid::Uuid::new_v4().to_string();
            sqlx::query(
                "INSERT INTO mfa_backup_codes (id, user_id, code_hash, created_at) VALUES ($1, $2, $3, $4)",
            )
            .bind(&id)
            .bind(&user_id)
            .bind(&hash)
            .bind(&now)
            .execute(&self.db)
            .await
            .map_err(|e| AppError::Internal(format!("Failed to store backup code: {}", e)))?;
            plaintext.push(raw);
        }
        Ok(plaintext)
    }

    async fn consume_backup_code(&self, username: &str, code: &str) -> Result<bool> {
        let user_id = self.user_id_for_username(username).await?;
        let rows: Vec<(String, String)> = sqlx::query_as(
            "SELECT id, code_hash FROM mfa_backup_codes WHERE user_id = $1 AND used_at IS NULL",
        )
        .bind(&user_id)
        .fetch_all(&self.db)
        .await
        .map_err(|e| AppError::Internal(format!("Backup code lookup failed: {}", e)))?;

        let normalized = code.trim().to_uppercase();
        for (id, hash) in rows {
            if bcrypt::verify(&normalized, &hash).unwrap_or(false) {
                sqlx::query("UPDATE mfa_backup_codes SET used_at = $1 WHERE id = $2")
                    .bind(Utc::now().to_rfc3339())
                    .bind(&id)
                    .execute(&self.db)
                    .await
                    .map_err(|e| {
                        AppError::Internal(format!("Failed to mark backup code used: {}", e))
                    })?;
                return Ok(true);
            }
        }
        Ok(false)
    }

    async fn clear_backup_codes_for_username(&self, username: &str) -> Result<()> {
        let user_id = self.user_id_for_username(username).await?;
        sqlx::query("DELETE FROM mfa_backup_codes WHERE user_id = $1")
            .bind(&user_id)
            .execute(&self.db)
            .await
            .map_err(|e| AppError::Internal(format!("Failed to clear backup codes: {}", e)))?;
        Ok(())
    }
}

#[derive(Debug, sqlx::FromRow)]
pub struct SessionRow {
    pub id: String,
    pub user_id: String,
    pub username: String,
    pub created_at: String,
    pub expires_at: String,
    pub revoked_at: Option<String>,
    pub last_used_at: Option<String>,
    pub client_ip: String,
}

#[derive(sqlx::FromRow)]
struct DbUserRow {
    id: String,
    username: String,
    email: String,
    password_hash: String,
    role: String,
    allowed_namespaces: String,
    extra_permissions: String,
    custom_role_id: Option<String>,
}

fn parse_role(role: &str) -> Role {
    match role.to_ascii_lowercase().as_str() {
        "admin" => Role::Admin,
        "developer" => Role::Developer,
        _ => Role::Viewer,
    }
}

fn parse_csv_list(raw: &str) -> Vec<String> {
    if raw.is_empty() {
        return vec![];
    }
    raw.split(',')
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .collect()
}
