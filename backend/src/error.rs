// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

use axum::{
    Json,
    http::StatusCode,
    response::{IntoResponse, Response},
};
use serde_json::json;
use std::fmt;

/// Application-wide error type
#[derive(Debug)]
pub enum AppError {
    /// Kubernetes API errors
    KubeError(kube::Error),
    /// No cluster is reachable
    Unavailable(String),
    /// Database errors
    DatabaseError(sqlx::Error),
    /// Not found errors
    NotFound(String),
    /// Validation errors
    ValidationError(String),
    /// Authentication errors
    AuthError(String),
    /// Authorization errors
    Forbidden(String),
    /// Conflict (optimistic concurrency)
    Conflict(String),
    /// Rate limit exceeded
    TooManyRequests(String),
    /// Internal server errors
    Internal(String),
    /// Configuration errors
    ConfigError(String),
    /// Keyless trial elapsed with no license key configured
    LicenseExpired(String),
}

impl fmt::Display for AppError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AppError::KubeError(e) => write!(f, "Kubernetes error: {}", e),
            AppError::Unavailable(msg) => write!(f, "Unavailable: {}", msg),
            AppError::DatabaseError(e) => write!(f, "Database error: {}", e),
            AppError::NotFound(msg) => write!(f, "Not found: {}", msg),
            AppError::ValidationError(msg) => write!(f, "Validation error: {}", msg),
            AppError::AuthError(msg) => write!(f, "Authentication error: {}", msg),
            AppError::Forbidden(msg) => write!(f, "Forbidden: {}", msg),
            AppError::Conflict(msg) => write!(f, "Conflict: {}", msg),
            AppError::TooManyRequests(msg) => write!(f, "Rate limited: {}", msg),
            AppError::Internal(msg) => write!(f, "Internal error: {}", msg),
            AppError::ConfigError(msg) => write!(f, "Configuration error: {}", msg),
            AppError::LicenseExpired(msg) => write!(f, "License expired: {}", msg),
        }
    }
}

impl std::error::Error for AppError {}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        // Log the full error details server-side
        tracing::error!("Request error: {}", self);

        let (status, error_message, error_code) = match &self {
            AppError::KubeError(kube::Error::Api(ae)) if ae.code == 404 => {
                (StatusCode::NOT_FOUND, ae.message.clone(), "NOT_FOUND")
            }
            // Admission and validation messages are what the user needs to act on.
            AppError::KubeError(kube::Error::Api(ae)) if matches!(ae.code, 409) => {
                (StatusCode::CONFLICT, ae.message.clone(), "KUBE_REJECTED")
            }
            // 403 covers both missing RBAC and admission (for example an absent
            // RuntimeClass); the message says which.
            AppError::KubeError(kube::Error::Api(ae)) if matches!(ae.code, 400 | 403 | 422) => {
                (StatusCode::BAD_REQUEST, ae.message.clone(), "KUBE_REJECTED")
            }
            AppError::KubeError(_) => (
                StatusCode::BAD_GATEWAY,
                "Kubernetes operation failed".to_string(),
                "KUBE_ERROR",
            ),
            AppError::Unavailable(msg) => {
                (StatusCode::SERVICE_UNAVAILABLE, msg.clone(), "UNAVAILABLE")
            }
            AppError::DatabaseError(_) => (
                StatusCode::INTERNAL_SERVER_ERROR,
                "Database operation failed".to_string(),
                "DB_ERROR",
            ),
            AppError::NotFound(msg) => (StatusCode::NOT_FOUND, msg.clone(), "NOT_FOUND"),
            AppError::ValidationError(msg) => {
                (StatusCode::BAD_REQUEST, msg.clone(), "VALIDATION_ERROR")
            }
            AppError::AuthError(msg) => (StatusCode::UNAUTHORIZED, msg.clone(), "AUTH_ERROR"),
            AppError::Forbidden(msg) => (StatusCode::FORBIDDEN, msg.clone(), "FORBIDDEN"),
            AppError::Conflict(msg) => (StatusCode::CONFLICT, msg.clone(), "CONFLICT"),
            AppError::TooManyRequests(msg) => {
                (StatusCode::TOO_MANY_REQUESTS, msg.clone(), "RATE_LIMITED")
            }
            AppError::Internal(_) => (
                StatusCode::INTERNAL_SERVER_ERROR,
                "An internal error occurred".to_string(),
                "INTERNAL_ERROR",
            ),
            AppError::ConfigError(_) => (
                StatusCode::INTERNAL_SERVER_ERROR,
                "Service configuration error".to_string(),
                "CONFIG_ERROR",
            ),
            AppError::LicenseExpired(msg) => {
                (StatusCode::PAYMENT_REQUIRED, msg.clone(), "LICENSE_EXPIRED")
            }
        };

        let body = Json(json!({
            "error": error_message,
            "code": error_code,
            "status": status.as_u16(),
        }));

        (status, body).into_response()
    }
}

// Conversions from various error types
impl From<kube::Error> for AppError {
    fn from(err: kube::Error) -> Self {
        AppError::KubeError(err)
    }
}

impl From<sqlx::Error> for AppError {
    fn from(err: sqlx::Error) -> Self {
        AppError::DatabaseError(err)
    }
}

impl From<anyhow::Error> for AppError {
    fn from(err: anyhow::Error) -> Self {
        AppError::Internal(err.to_string())
    }
}

impl From<serde_json::Error> for AppError {
    fn from(err: serde_json::Error) -> Self {
        AppError::Internal(format!("JSON error: {}", err))
    }
}

impl From<std::io::Error> for AppError {
    fn from(err: std::io::Error) -> Self {
        AppError::Internal(format!("I/O error: {}", err))
    }
}

pub type Result<T> = std::result::Result<T, AppError>;
