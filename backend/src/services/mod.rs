// Service layer for business logic
// This layer sits between routes and kube clients

pub mod vm_service;
pub mod metrics_service;
pub mod auth_service;

pub use vm_service::VmService;
pub use metrics_service::MetricsService;
pub use auth_service::AuthService;
