// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

// Service layer for business logic
// This layer sits between routes and kube clients

pub mod audit_service;
pub mod auth_service;
pub mod backup_policy_sync_service;
pub mod change_tracker;
pub mod cluster_kube;
pub mod cluster_manager;
pub mod console_service;
pub mod event_service;
pub mod gitops_sync_service;
pub mod gitops_vm_sync_service;
pub mod guest_agent_service;
pub mod guestkit_agent_service;
pub mod guestkit_ca;
pub mod incident_service;
pub mod ldap_auth;
pub mod leader_election;
pub mod metrics_service;
pub mod mfa_service;
pub mod migration_service;
pub mod network_debug_service;
pub mod network_service;
pub mod notification_service;
pub mod notification_worker;
pub mod plugin_service;
pub mod root_cause_service;
pub mod exposure_service;
pub mod security_group_service;
pub mod security_service;
pub mod settings_service;
pub mod snapshot_scheduler;
pub mod ssh_key_service;
pub mod state_intelligence;
pub mod storage_intelligence;
pub mod storage_service;
pub mod template_service;
pub mod topology_service;
pub mod velero_service;
pub mod vm_service;

pub use audit_service::AuditService;
pub use auth_service::AuthService;
pub use change_tracker::ChangeTracker;
pub use console_service::ConsoleService;
pub use event_service::EventService;
pub use exposure_service::ExposureService;
pub use guest_agent_service::GuestAgentService;
pub use incident_service::IncidentService;
pub use metrics_service::MetricsService;
pub use migration_service::MigrationService;
pub use network_debug_service::NetworkDebugService;
pub use network_service::NetworkService;
pub use plugin_service::PluginService;
pub use root_cause_service::RootCauseService;
pub use security_group_service::SecurityGroupService;
pub use security_service::SecurityService;
pub use state_intelligence::StateIntelligenceService;
pub use storage_intelligence::StorageIntelligenceService;
pub use storage_service::StorageService;
pub use template_service::TemplateService;
pub use topology_service::TopologyService;
pub use vm_service::{cloud_init_secret_name, VmService};
