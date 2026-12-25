// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

//! Compares a launch digest the caller supplies with an allow list.
//!
//! This is a string comparison. It is not remote attestation: no quote is
//! verified and nothing proves the digest came from the hardware.

use serde::Serialize;

pub const ALLOW_LIST_ENV: &str = "RAGNAROK_ALLOWED_LAUNCH_DIGESTS";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum DigestResult {
    Listed,
    NotListed,
    NoAllowList,
}

pub fn check(digest: &str, allow_list: &str) -> DigestResult {
    let allowed: Vec<&str> = allow_list
        .split(',')
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .collect();
    if allowed.is_empty() {
        DigestResult::NoAllowList
    } else if allowed
        .iter()
        .any(|a| a.eq_ignore_ascii_case(digest.trim()))
    {
        DigestResult::Listed
    } else {
        DigestResult::NotListed
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_allow_list_never_passes() {
        assert_eq!(check("abc", ""), DigestResult::NoAllowList);
        assert_eq!(check("abc", "abd, ABC"), DigestResult::Listed);
        assert_eq!(check("abc", "abd"), DigestResult::NotListed);
        assert_eq!(check("", "abd"), DigestResult::NotListed);
    }
}
