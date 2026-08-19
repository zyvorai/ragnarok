// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

pub mod audit;
pub mod auth;
pub mod client_ip;
pub mod cluster;
pub mod license;
pub mod permissions;
pub mod prometheus;
pub mod quota;
pub mod rate_limit;
pub mod request_id;

pub use auth::{require_admin, require_auth, require_write_access};
pub use license::require_active_license;
pub use permissions::{check_permission, has_permission, permissions_for_role, Permission};
pub use rate_limit::global_rate_limit;
pub use request_id::request_id;
