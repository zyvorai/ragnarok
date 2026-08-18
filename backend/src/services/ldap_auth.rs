// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

use ldap3::{LdapConn, Scope, SearchEntry};
use tracing::warn;

use crate::error::{AppError, Result};
use crate::models::Role;
use crate::services::settings_service::LdapEffectiveConfig;

pub struct LdapUser {
    pub username: String,
    pub email: String,
    pub role: Role,
}

/// Bind against LDAP with user credentials. Returns user info on success.
pub fn authenticate_ldap(
    cfg: &LdapEffectiveConfig,
    username: &str,
    password: &str,
) -> Result<LdapUser> {
    let url = cfg
        .url
        .as_deref()
        .ok_or_else(|| AppError::Internal("LDAP URL not configured".into()))?;
    let base_dn = cfg
        .base_dn
        .as_deref()
        .ok_or_else(|| AppError::Internal("LDAP base DN not configured".into()))?;

    let filter = cfg.user_filter.replace("{username}", username);

    let mut ldap = LdapConn::new(url)
        .map_err(|e| AppError::AuthError(format!("LDAP connection failed: {}", e)))?;

    // Directory servers that disable anonymous search (the default for Active
    // Directory and most hardened LDAP setups) require an authenticated
    // service-account bind before the user-lookup search below; skipping this
    // made every real-directory login fail with a generic "Invalid
    // credentials" even though `test_ldap` (which does bind first) reported
    // the connection healthy.
    if let (Some(bind_dn), Some(bind_password)) =
        (cfg.bind_dn.as_deref(), cfg.bind_password.as_deref())
    {
        ldap.simple_bind(bind_dn, bind_password)
            .map_err(|e| AppError::AuthError(format!("LDAP service bind failed: {}", e)))?
            .success()
            .map_err(|e| AppError::AuthError(format!("LDAP service bind failed: {}", e)))?;
    }

    let rs = ldap
        .search(base_dn, Scope::Subtree, &filter, vec!["mail", "cn", "uid"])
        .map_err(|e| AppError::AuthError(format!("LDAP search failed: {}", e)))?;

    let (entries, _) = rs
        .success()
        .map_err(|e| AppError::AuthError(format!("LDAP search error: {}", e)))?;

    if entries.is_empty() {
        return Err(AppError::AuthError("Invalid credentials".to_string()));
    }

    let entry = SearchEntry::construct(entries[0].clone());
    let user_dn = entry.dn;

    ldap.simple_bind(&user_dn, password)
        .map_err(|e| AppError::AuthError(format!("LDAP bind failed: {}", e)))?
        .success()
        .map_err(|e| AppError::AuthError(format!("LDAP authentication failed: {}", e)))?;

    let email = entry
        .attrs
        .get("mail")
        .and_then(|v| v.first())
        .cloned()
        .unwrap_or_else(|| format!("{}@ldap.local", username));

    let role = cfg.default_role.clone();

    Ok(LdapUser {
        username: username.to_string(),
        email,
        role,
    })
}

pub fn try_ldap(cfg: &LdapEffectiveConfig, username: &str, password: &str) -> Option<LdapUser> {
    if !cfg.enabled {
        return None;
    }
    match authenticate_ldap(cfg, username, password) {
        Ok(u) => Some(u),
        Err(e) => {
            warn!("LDAP auth failed for {}: {}", username, e);
            None
        }
    }
}
