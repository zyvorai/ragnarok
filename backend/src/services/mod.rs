// Service layer for business logic
// This layer sits between routes and kube clients

pub mod auth_service;
pub mod console_service;
pub mod metrics_service;
pub mod network_service;
pub mod storage_service;
pub mod vm_service;

pub use auth_service::AuthService;
pub use console_service::ConsoleService;
pub use metrics_service::MetricsService;
pub use network_service::NetworkService;
pub use storage_service::StorageService;
pub use vm_service::VmService;
