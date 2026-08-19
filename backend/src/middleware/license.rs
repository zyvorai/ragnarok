// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

use axum::{
    extract::{Request, State},
    middleware::Next,
    response::Response,
};

use crate::error::AppError;
use crate::licensing;
use crate::AppState;

/// Blocks authenticated API access once the keyless trial has elapsed with no license
/// key configured. Runs after `require_auth`, so an unauthenticated caller still gets a
/// 401 rather than this 402.
pub async fn require_active_license(
    State(state): State<AppState>,
    req: Request,
    next: Next,
) -> Result<Response, AppError> {
    let status = licensing::status(&state.db, &state.config.license_key).await?;
    if status.trial_expired {
        return Err(AppError::LicenseExpired(
            "Your 30-day Ragnarok trial has ended. Set a license key (RAGNAROK_LICENSE_KEY, \
             or the Helm chart's license.key / license.existingSecret) to continue -- \
             contact sales@zyvor.dev."
                .to_string(),
        ));
    }
    Ok(next.run(req).await)
}
