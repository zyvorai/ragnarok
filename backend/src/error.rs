use axum::{
    http::StatusCode,
    response::{IntoResponse, Response},
    Json,
};
use serde_json::json;
use std::fmt;

/// Application-wide error type
#[derive(Debug)]
pub enum AppError {
    /// Kubernetes API errors
    KubeError(kube::Error),
    /// KubeVirt specific errors
    VirtError(String),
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
    /// Internal server errors
    Internal(String),
    /// Configuration errors
    ConfigError(String),
}

impl fmt::Display for AppError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AppError::KubeError(e) => write!(f, "Kubernetes error: {}", e),
            AppError::VirtError(msg) => write!(f, "KubeVirt error: {}", msg),
            AppError::DatabaseError(e) => write!(f, "Database error: {}", e),
            AppError::NotFound(msg) => write!(f, "Not found: {}", msg),
            AppError::ValidationError(msg) => write!(f, "Validation error: {}", msg),
            AppError::AuthError(msg) => write!(f, "Authentication error: {}", msg),
            AppError::Forbidden(msg) => write!(f, "Forbidden: {}", msg),
            AppError::Internal(msg) => write!(f, "Internal error: {}", msg),
            AppError::ConfigError(msg) => write!(f, "Configuration error: {}", msg),
        }
    }
}

impl std::error::Error for AppError {}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        // Log the full error details server-side
        tracing::error!("Request error: {}", self);

        let (status, error_message, error_code) = match &self {
            AppError::KubeError(_) => (
                StatusCode::BAD_GATEWAY,
                "Kubernetes operation failed".to_string(),
                "KUBE_ERROR",
            ),
            AppError::VirtError(msg) => (StatusCode::BAD_REQUEST, msg.clone(), "VIRT_ERROR"),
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
        };

        let body = Json(json!({
            "error": error_message,
            "code": error_code,
            "status": status.as_u16(),
        }));

        tracing::debug!("Error response: status={} code={}", status.as_u16(), error_code);
        (status, body).into_response()
    }
}

// Conversions from various error types
impl From<kube::Error> for AppError {
    fn from(err: kube::Error) -> Self {
        tracing::debug!("Converting kube::Error to AppError: {}", err);
        AppError::KubeError(err)
    }
}

impl From<sqlx::Error> for AppError {
    fn from(err: sqlx::Error) -> Self {
        tracing::debug!("Converting sqlx::Error to AppError: {}", err);
        AppError::DatabaseError(err)
    }
}

impl From<anyhow::Error> for AppError {
    fn from(err: anyhow::Error) -> Self {
        tracing::debug!("Converting anyhow::Error to AppError: {}", err);
        AppError::Internal(err.to_string())
    }
}

impl From<serde_json::Error> for AppError {
    fn from(err: serde_json::Error) -> Self {
        tracing::debug!("Converting serde_json::Error to AppError: {}", err);
        AppError::Internal(format!("JSON error: {}", err))
    }
}

impl From<std::io::Error> for AppError {
    fn from(err: std::io::Error) -> Self {
        tracing::debug!("Converting std::io::Error to AppError: {}", err);
        AppError::Internal(format!("I/O error: {}", err))
    }
}

pub type Result<T> = std::result::Result<T, AppError>;
