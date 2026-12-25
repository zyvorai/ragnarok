// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

use axum::{extract::State, response::Json};

use crate::AppState;
use crate::error::Result;
use crate::licensing::LicenseStatus;

/// Public (unauthenticated) so the login screen can show a trial/expired banner.
pub async fn get_license_status(State(state): State<AppState>) -> Result<Json<LicenseStatus>> {
    let status = crate::licensing::status(&state.db, &state.config.license_key).await?;
    Ok(Json(status))
}
