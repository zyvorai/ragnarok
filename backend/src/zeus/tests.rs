// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.

#[cfg(test)]
mod router_tests {
    use crate::zeus::router::AgentRouter;
    use crate::zeus::types::ZeusAgentId;

    #[test]
    fn routes_cost_questions() {
        let agent = AgentRouter::resolve(None, "Which VMs are most expensive this month?");
        assert!(matches!(agent, ZeusAgentId::Cost));
    }

    #[test]
    fn routes_devops_questions() {
        let agent = AgentRouter::resolve(None, "How do I fix the CI/CD pipeline deploy failure?");
        assert!(matches!(agent, ZeusAgentId::Devops));
    }
}

#[cfg(test)]
mod crypto_tests {
    use crate::zeus::crypto::{decrypt_secret, encrypt_secret, mask_api_key};

    #[test]
    fn encrypt_roundtrip() {
        let enc = encrypt_secret("sk-test-key-12345", "jwt-secret");
        let dec = decrypt_secret(&enc, "jwt-secret").unwrap();
        assert_eq!(dec, "sk-test-key-12345");
    }

    #[test]
    fn masks_keys() {
        assert!(mask_api_key("sk-abcdefghijklmnop").contains("..."));
    }
}
