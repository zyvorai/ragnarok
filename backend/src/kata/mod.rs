// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

//! The Kata Containers features: RuntimeClass and pod detection, runtime pools,
//! pod create/list/delete, templates and a launch digest comparison.

pub mod catalog;
pub mod digest;
pub mod inventory;
pub mod pools;
pub mod workload;

/// Label put on every pod created here. List and delete only touch pods that carry it.
pub const KATA_POD_LABEL: &str = "ragnarok.zyvor.dev/kata-workload";
pub const KATA_POOL_LABEL: &str = "ragnarok.zyvor.dev/runtime-pool";
