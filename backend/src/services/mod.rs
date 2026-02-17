// Service layer for business logic
// This layer sits between routes and kube clients

pub mod vm_service;
pub mod metrics_service;
pub mod auth_service;
pub mod network_service;
pub mod storage_service;
pub mod console_service;

pub use vm_service::VmService;
pub use metrics_service::MetricsService;
pub use auth_service::AuthService;
pub use network_service::NetworkService;
pub use storage_service::StorageService;
pub use console_service::ConsoleService;
