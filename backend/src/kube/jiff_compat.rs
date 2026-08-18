// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

//! k8s-openapi 0.28 switched its `Time`/`MicroTime` wire types from `chrono::DateTime<Utc>`
//! to `k8s_openapi::jiff::Timestamp` (the `jiff` crate). The rest of Ragnarok is built on
//! `chrono` throughout (DB rows, API responses, `AuditService`, etc.), so these are small
//! conversion helpers used at every K8s-object boundary rather than threading `jiff` through
//! the whole codebase. Both types are RFC 3339 at their core, so the conversion is exact.

use chrono::{DateTime, Utc};
use k8s_openapi::jiff::Timestamp;

pub fn jiff_to_chrono(ts: &Timestamp) -> DateTime<Utc> {
    DateTime::parse_from_rfc3339(&ts.to_string())
        .map(|dt| dt.with_timezone(&Utc))
        .unwrap_or_else(|_| Utc::now())
}

pub fn jiff_to_rfc3339(ts: &Timestamp) -> String {
    ts.to_string()
}

pub fn chrono_to_jiff(dt: DateTime<Utc>) -> Timestamp {
    dt.to_rfc3339().parse().unwrap_or_else(|_| Timestamp::now())
}
