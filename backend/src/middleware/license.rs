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

/// Blocks authenticated API access once the signed trial token is missing,
/// invalid, or expired. Runs after `require_auth`, so an unauthenticated caller
/// still gets a 401 rather than this 402.
///
/// Skipped outside `environment=production` (see `Config::is_production`), the
/// same convention used to relax JWT_SECRET and CORS-wildcard checks in dev --
/// a local/dev deploy shouldn't need a signed trial.token to exercise the API.
pub async fn require_active_license(
    State(state): State<AppState>,
    req: Request,
    next: Next,
) -> Result<Response, AppError> {
    if !state.config.is_production() {
        return Ok(next.run(req).await);
    }
    let status = licensing::status(&state.db, &state.config.license_key).await?;
    if status.trial_expired {
        return Err(AppError::LicenseExpired(
            "Your Ragnarok evaluation token is missing, invalid, or expired. \
             Place a signed trial.token beside the binary, or set \
             RAGNAROK_TRIAL_TOKEN / RAGNAROK_LICENSE_KEY (Helm: license.key). \
             Contact sales@zyvor.dev."
                .to_string(),
        ));
    }
    Ok(next.run(req).await)
}
