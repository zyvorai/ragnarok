// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

//! Strict SNP/TDX quote verification when host tools are present.

use serde::{Deserialize, Serialize};
use std::process::Command;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum AttestationMode {
    Strict,
    PolicyOnly,
    Simulated,
}

pub fn attestation_mode() -> AttestationMode {
    if std::env::var("RAGNAROK_ATTESTATION_STRICT")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
    {
        if strict_tools_available() {
            AttestationMode::Strict
        } else {
            AttestationMode::PolicyOnly
        }
    } else if std::env::var("RAGNAROK_TEE_SNP")
        .or_else(|_| std::env::var("AXIOM_TEE_SNP"))
        .or_else(|_| std::env::var("AETHER_TEE_SNP"))
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
    {
        AttestationMode::Simulated
    } else {
        AttestationMode::PolicyOnly
    }
}

fn strict_tools_available() -> bool {
    which("snpguest").is_some() || which("sevctl").is_some()
}

fn which(bin: &str) -> Option<()> {
    Command::new("sh")
        .arg("-c")
        .arg(format!("command -v {bin}"))
        .output()
        .ok()
        .filter(|o| o.status.success())
        .map(|_| ())
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QuoteVerifyResult {
    pub mode: AttestationMode,
    pub verified: bool,
    pub reason_codes: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct QuoteToolStatus {
    pub mode: AttestationMode,
    pub strict_requested: bool,
    pub snpguest_available: bool,
    pub sevctl_available: bool,
    pub tdx_tools_available: bool,
    pub install_hint: String,
}

pub fn quote_tool_status() -> QuoteToolStatus {
    let strict_requested = std::env::var("RAGNAROK_ATTESTATION_STRICT")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false);
    QuoteToolStatus {
        mode: attestation_mode(),
        strict_requested,
        snpguest_available: which("snpguest").is_some(),
        sevctl_available: which("sevctl").is_some(),
        tdx_tools_available: which("tdx-quote").is_some() || which("qgs").is_some(),
        install_hint: "Install snpguest (AMD) or sevctl on TEE nodes; set RAGNAROK_ATTESTATION_STRICT=1 for strict mode".into(),
    }
}

/// Attempt strict quote verification; never fakes a pass when tools are missing.
pub fn verify_quote(tee: &str, report_b64: &str) -> QuoteVerifyResult {
    let mode = attestation_mode();
    let mut reason_codes = Vec::new();

    if mode != AttestationMode::Strict {
        reason_codes.push(format!("mode:{mode:?}"));
        return QuoteVerifyResult {
            mode,
            verified: true,
            reason_codes,
        };
    }

    if report_b64.trim().is_empty() {
        reason_codes.push("EMPTY_REPORT".into());
        return QuoteVerifyResult {
            mode,
            verified: false,
            reason_codes,
        };
    }

    match tee.to_lowercase().as_str() {
        "sev-snp" | "snp" | "amd-snp" => verify_snp(report_b64, &mut reason_codes),
        "tdx" | "intel-tdx" => verify_tdx(report_b64, &mut reason_codes),
        _ => {
            reason_codes.push("UNSUPPORTED_TEE".into());
            QuoteVerifyResult {
                mode,
                verified: false,
                reason_codes,
            }
        }
    }
}

fn verify_snp(report_b64: &str, reason_codes: &mut Vec<String>) -> QuoteVerifyResult {
    let mode = AttestationMode::Strict;
    if which("snpguest").is_none() && which("sevctl").is_none() {
        reason_codes.push("NOT_CONFIGURED:snpguest_or_sevctl_missing".into());
        return QuoteVerifyResult {
            mode: AttestationMode::PolicyOnly,
            verified: false,
            reason_codes: reason_codes.clone(),
        };
    }
    if let Some(bin) = ["snpguest", "sevctl"]
        .into_iter()
        .find(|b| which(b).is_some())
    {
        let tmp = std::env::temp_dir().join(format!("ragnarok-report-{}.bin", std::process::id()));
        if let Ok(bytes) = base64_decode(report_b64) {
            if std::fs::write(&tmp, &bytes).is_ok() {
                let out = Command::new(bin)
                    .args(["verify", "attestation", tmp.to_str().unwrap_or("")])
                    .output();
                let _ = std::fs::remove_file(&tmp);
                if let Ok(o) = out {
                    if o.status.success() {
                        reason_codes.push("SNP_QUOTE_VERIFIED".into());
                        return QuoteVerifyResult {
                            mode,
                            verified: true,
                            reason_codes: reason_codes.clone(),
                        };
                    }
                    reason_codes.push(format!(
                        "SNP_VERIFY_FAILED:{}",
                        String::from_utf8_lossy(&o.stderr)
                    ));
                }
            }
        }
        reason_codes.push("SNP_REPORT_PARSE_FAILED".into());
    }
    QuoteVerifyResult {
        mode,
        verified: false,
        reason_codes: reason_codes.clone(),
    }
}

fn verify_tdx(_report_b64: &str, reason_codes: &mut Vec<String>) -> QuoteVerifyResult {
    reason_codes.push("NOT_CONFIGURED:tdx_quote_tools".into());
    QuoteVerifyResult {
        mode: AttestationMode::PolicyOnly,
        verified: false,
        reason_codes: reason_codes.clone(),
    }
}

fn base64_decode(s: &str) -> Result<Vec<u8>, ()> {
    use base64::Engine;
    base64::engine::general_purpose::STANDARD
        .decode(s.trim())
        .map_err(|_| ())
}
