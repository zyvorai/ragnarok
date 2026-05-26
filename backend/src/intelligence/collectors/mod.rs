// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

//! Evidence collectors for Copilot investigations.

mod vm_investigation;

pub use vm_investigation::collect_vm_signals;
