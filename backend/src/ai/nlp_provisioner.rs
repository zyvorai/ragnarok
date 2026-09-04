// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

use crate::error::Result;
use crate::models::CreateVmRequest;
use serde::{Deserialize, Serialize};
use tracing::info;

/// Natural Language Processing for VM provisioning
/// Allows users to create VMs using plain English commands

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NlpRequest {
    pub prompt: String,
    #[serde(default)]
    pub context: Option<String>,
    #[serde(default)]
    pub ssh_keys: Option<Vec<String>>,
    #[serde(default)]
    pub initial_root_password: Option<String>,
    #[serde(default)]
    pub cloud_init_use_secret: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NlpResponse {
    pub understood_intent: String,
    pub parsed_request: CreateVmRequest,
    pub confidence: f64,
    pub suggested_command: String,
    pub warnings: Vec<String>,
}

pub struct NlpProvisioner {
    openai_api_key: Option<String>,
    openai_base_url: Option<String>,
    openai_model: Option<String>,
}

impl NlpProvisioner {
    pub fn new(config: &crate::config::Config) -> Self {
        Self {
            openai_api_key: config.openai_api_key.clone(),
            openai_base_url: config.openai_base_url.clone(),
            openai_model: config.openai_model.clone(),
        }
    }

    /// Heuristic-only parser (tests and offline use).
    pub fn new_heuristic() -> Self {
        Self {
            openai_api_key: None,
            openai_base_url: None,
            openai_model: None,
        }
    }

    /// Parse natural language request and convert to VM creation request
    pub async fn parse_request(&self, nlp_request: NlpRequest) -> Result<NlpResponse> {
        info!("AI parsing request: {}", nlp_request.prompt);

        if let Some(llm) = self.try_llm_parse(&nlp_request).await? {
            return Ok(llm);
        }

        let prompt = nlp_request.prompt.to_lowercase();

        // AI-powered intent recognition
        let intent = self.identify_intent(&prompt);
        let mut parsed_request = self.extract_vm_specs(&prompt)?;

        if let Some(keys) = nlp_request.ssh_keys.filter(|k| !k.is_empty()) {
            let mut merged = parsed_request.ssh_keys.unwrap_or_default();
            merged.extend(keys);
            merged.sort();
            merged.dedup();
            parsed_request.ssh_keys = if merged.is_empty() {
                None
            } else {
                Some(merged)
            };
        }
        if let Some(p) = nlp_request
            .initial_root_password
            .filter(|s| !s.trim().is_empty())
        {
            parsed_request.initial_root_password = Some(p);
        }
        if nlp_request.cloud_init_use_secret.is_some() {
            parsed_request.cloud_init_use_secret = nlp_request.cloud_init_use_secret;
        }

        let confidence = self.calculate_confidence(&prompt, &parsed_request);
        let warnings = self.generate_warnings(&parsed_request);

        Ok(NlpResponse {
            understood_intent: intent,
            parsed_request,
            confidence,
            suggested_command: self.generate_cli_equivalent(&nlp_request.prompt),
            warnings,
        })
    }

    /// Identify the intent from natural language
    fn identify_intent(&self, prompt: &str) -> String {
        if prompt.contains("create") || prompt.contains("make") || prompt.contains("spin up") {
            "Create Virtual Machine".to_string()
        } else if prompt.contains("delete") || prompt.contains("remove") {
            "Delete Virtual Machine".to_string()
        } else if prompt.contains("scale") || prompt.contains("resize") {
            "Scale Virtual Machine".to_string()
        } else {
            "Create Virtual Machine (inferred)".to_string()
        }
    }

    /// Extract VM specifications from natural language
    fn extract_vm_specs(&self, prompt: &str) -> Result<CreateVmRequest> {
        let mut cpu = 2;
        let mut memory = "4Gi".to_string();
        let mut disk = "20Gi".to_string();
        let mut name = "ai-generated-vm".to_string();
        let auto_start = true;

        // CPU extraction with AI pattern matching
        if let Some(cores) = self.extract_number_before(prompt, &["core", "cores", "cpu", "cpus"]) {
            cpu = cores;
        }

        // Memory extraction
        if let Some(mem) = self.extract_memory(prompt) {
            memory = mem;
        }

        // Disk extraction
        if let Some(d) = self.extract_storage(prompt) {
            disk = d;
        }

        // OS detection with NLP
        let image = self.detect_os(prompt);

        // Name extraction
        if let Some(n) = self.extract_name(prompt) {
            name = n;
        }

        Ok(CreateVmRequest {
            name,
            namespace: None,
            cpu,
            memory,
            disk,
            image,
            network: None,
            auto_start: Some(auto_start),
            source_type: None,
            pvc_name: None,
            datavolume_name: None,
            source_url: None,
            ssh_keys: None,
            ssh_key_ids: None,
            initial_root_password: None,
            cloud_init_use_secret: None,
            template_id: None,
            labels: None,
            confidential: None,
            security_profile: None,
            runtime_pool_ref: None,
            custom_user_data: None,
            security_groups: None,
            exposure: None,
            static_network: None,
        })
    }

    fn extract_number_before(&self, text: &str, keywords: &[&str]) -> Option<u32> {
        for keyword in keywords {
            if let Some(pos) = text.find(keyword) {
                let before = &text[..pos];
                if let Some(num_str) = before.split_whitespace().last() {
                    if let Ok(num) = num_str.parse::<u32>() {
                        return Some(num);
                    }
                }
            }
        }
        None
    }

    fn extract_memory(&self, text: &str) -> Option<String> {
        use std::sync::OnceLock;
        // Look for patterns like "8GB", "16 GB", "4Gi"
        static MEM_PATTERNS: OnceLock<Vec<(regex::Regex, &str)>> = OnceLock::new();
        let patterns = MEM_PATTERNS.get_or_init(|| {
            vec![
                (regex::Regex::new(r"(\d+)\s*gi").unwrap(), "Gi"),
                (regex::Regex::new(r"(\d+)\s*gb").unwrap(), "Gi"),
            ]
        });

        for (re, suffix) in patterns {
            if let Some(caps) = re.captures(text) {
                if let Some(num) = caps.get(1) {
                    return Some(format!("{}{}", num.as_str(), suffix));
                }
            }
        }

        None
    }

    fn extract_storage(&self, text: &str) -> Option<String> {
        use std::sync::OnceLock;
        // Look for patterns like "100GB disk", "50 gb storage" — context-aware
        static STORAGE_CONTEXT_RE: OnceLock<regex::Regex> = OnceLock::new();
        let context_re = STORAGE_CONTEXT_RE.get_or_init(|| {
            regex::Regex::new(r"(\d+)\s*(?:gb|gi)\s*(?:disk|storage|ssd|hdd|nvme|volume)").unwrap()
        });

        // First: try context-aware match (number near disk/storage keywords)
        if let Some(caps) = context_re.captures(text) {
            if let Some(val) = caps.get(1).and_then(|m| m.as_str().parse::<u64>().ok()) {
                return Some(format!("{}Gi", val));
            }
        }

        // Fallback: find all numeric+gb matches and pick the largest (>= 10Gi)
        // but exclude values that appear near memory/ram keywords
        static STORAGE_RE: OnceLock<regex::Regex> = OnceLock::new();
        let re = STORAGE_RE.get_or_init(|| regex::Regex::new(r"(\d+)\s*(?:gb|gi)").unwrap());

        let mut candidates: Vec<u64> = Vec::new();
        for caps in re.captures_iter(text) {
            if let Some(m) = caps.get(0) {
                let start = m.start().saturating_sub(15);
                let end = (m.end() + 15).min(text.len());
                let context = &text[start..end];
                // Skip values in memory/ram context
                if context.contains("memory") || context.contains("ram") || context.contains("mem ")
                {
                    continue;
                }
                if let Some(val) = caps.get(1).and_then(|c| c.as_str().parse::<u64>().ok()) {
                    candidates.push(val);
                }
            }
        }

        if let Some(&max_val) = candidates.iter().max() {
            if max_val >= 10 {
                return Some(format!("{}Gi", max_val));
            }
        }

        None
    }

    fn detect_os(&self, text: &str) -> String {
        // AI-powered OS detection
        if text.contains("ubuntu") {
            if text.contains("22.04") || text.contains("jammy") {
                "quay.io/containerdisks/ubuntu:22.04".to_string()
            } else if text.contains("20.04") || text.contains("focal") {
                "quay.io/containerdisks/ubuntu:20.04".to_string()
            } else {
                "quay.io/containerdisks/ubuntu:22.04".to_string()
            }
        } else if text.contains("windows") {
            "kubevirt/windows-server-2022".to_string()
        } else if text.contains("rhel") || text.contains("red hat") {
            "quay.io/containerdisks/rhel:9".to_string()
        } else if text.contains("fedora") {
            "quay.io/containerdisks/fedora:latest".to_string()
        } else if text.contains("debian") {
            "quay.io/containerdisks/debian:11".to_string()
        } else if text.contains("centos") {
            "quay.io/containerdisks/centos:stream9".to_string()
        } else {
            // Default to Ubuntu
            "quay.io/containerdisks/ubuntu:22.04".to_string()
        }
    }

    fn extract_name(&self, text: &str) -> Option<String> {
        // Look for "named" or "called" patterns
        let raw_name = if let Some(pos) = text.find("named") {
            text[pos + 5..]
                .split_whitespace()
                .next()
                .map(|s| s.trim_matches(|c: char| !c.is_alphanumeric() && c != '-'))
                .map(String::from)
        } else if let Some(pos) = text.find("called") {
            text[pos + 6..]
                .split_whitespace()
                .next()
                .map(|s| s.trim_matches(|c: char| !c.is_alphanumeric() && c != '-'))
                .map(String::from)
        } else {
            None
        };

        // Sanitize to valid K8s name
        raw_name.and_then(|name| {
            let name: String = name
                .to_lowercase()
                .chars()
                .filter(|c| c.is_alphanumeric() || *c == '-')
                .collect::<String>()
                .trim_matches('-')
                .to_string();
            if name.is_empty() || name.len() > 63 {
                None
            } else {
                Some(name)
            }
        })
    }

    fn calculate_confidence(&self, prompt: &str, request: &CreateVmRequest) -> f64 {
        let mut score = 0.0;
        let mut checks = 0.0;

        // Check if we found a name
        if request.name != "ai-generated-vm" {
            score += 20.0;
        }
        checks += 20.0;

        // Check if we detected an OS
        if prompt.contains("ubuntu") || prompt.contains("windows") || prompt.contains("rhel") {
            score += 30.0;
        }
        checks += 30.0;

        // Check if we found resource specs
        if prompt.contains("cpu") || prompt.contains("core") {
            score += 25.0;
        }
        checks += 25.0;

        if prompt.contains("memory") || prompt.contains("ram") || prompt.contains("gb") {
            score += 25.0;
        }
        checks += 25.0;

        (score / checks) * 100.0
    }

    fn generate_warnings(&self, request: &CreateVmRequest) -> Vec<String> {
        let mut warnings = Vec::new();

        if request.cpu > 8 {
            warnings.push(format!(
                "High CPU allocation ({} cores) detected - ensure your cluster has capacity",
                request.cpu
            ));
        }

        let memory_gb: f64 = request.memory.trim_end_matches("Gi").parse().unwrap_or(0.0);
        if memory_gb > 16.0 {
            warnings.push(format!(
                "High memory allocation ({}) detected - verify cluster resources",
                request.memory
            ));
        }

        if request.name == "ai-generated-vm" {
            warnings.push("No specific name detected - using auto-generated name".to_string());
        }

        warnings
    }

    fn generate_cli_equivalent(&self, prompt: &str) -> String {
        // Strip control characters from prompt before embedding
        let sanitized_prompt: String = prompt
            .chars()
            .filter(|c| !c.is_control() || *c == '\n')
            .take(200) // Limit length in output
            .collect();
        // Generate equivalent kubectl/virtctl command
        format!(
            "# AI interpreted your request:\n# '{}'\n# You could also use:\nvirtctl create vm ...",
            sanitized_prompt
        )
    }

    async fn try_llm_parse(&self, nlp_request: &NlpRequest) -> Result<Option<NlpResponse>> {
        let api_key = match &self.openai_api_key {
            Some(k) if !k.is_empty() => k,
            _ => return Ok(None),
        };
        let base = self
            .openai_base_url
            .as_deref()
            .unwrap_or("https://api.openai.com/v1");
        let model = self.openai_model.as_deref().unwrap_or("gpt-4o-mini");

        let system = "You are a VM provisioning assistant. Respond with JSON only: \
            {\"name\":\"vm-name\",\"cpu\":2,\"memory\":\"4Gi\",\"disk\":\"20Gi\",\"image\":\"ubuntu:22.04\",\
            \"network\":\"default\",\"auto_start\":true,\"understood_intent\":\"short summary\"}";

        let body = serde_json::json!({
            "model": model,
            "messages": [
                {"role": "system", "content": system},
                {"role": "user", "content": nlp_request.prompt}
            ],
            "temperature": 0.2,
            "response_format": { "type": "json_object" }
        });

        let http = reqwest::Client::new();
        let res = http
            .post(format!("{}/chat/completions", base.trim_end_matches('/')))
            .bearer_auth(api_key)
            .json(&body)
            .send()
            .await
            .map_err(|e| crate::error::AppError::Internal(format!("LLM request failed: {}", e)))?;

        if !res.status().is_success() {
            tracing::warn!("LLM parse failed: {}", res.status());
            return Ok(None);
        }

        let v: serde_json::Value = res.json().await.map_err(|e| {
            crate::error::AppError::Internal(format!("LLM response parse error: {}", e))
        })?;
        let content = v["choices"][0]["message"]["content"]
            .as_str()
            .unwrap_or("{}");
        let parsed: serde_json::Value = serde_json::from_str(content).unwrap_or_default();

        let name = parsed["name"].as_str().unwrap_or("ai-vm").to_string();
        let mut req = CreateVmRequest {
            name: name.clone(),
            namespace: None,
            cpu: parsed["cpu"].as_u64().unwrap_or(2) as u32,
            memory: parsed["memory"].as_str().unwrap_or("4Gi").to_string(),
            disk: parsed["disk"].as_str().unwrap_or("20Gi").to_string(),
            image: parsed["image"]
                .as_str()
                .unwrap_or("ubuntu:22.04")
                .to_string(),
            network: parsed["network"].as_str().map(String::from),
            auto_start: Some(parsed["auto_start"].as_bool().unwrap_or(true)),
            source_type: None,
            pvc_name: None,
            datavolume_name: None,
            source_url: None,
            ssh_keys: nlp_request.ssh_keys.clone(),
            ssh_key_ids: None,
            initial_root_password: nlp_request.initial_root_password.clone(),
            cloud_init_use_secret: nlp_request.cloud_init_use_secret,
            template_id: None,
            labels: None,
            confidential: None,
            security_profile: None,
            runtime_pool_ref: None,
            custom_user_data: None,
            security_groups: None,
            exposure: None,
            static_network: None,
        };

        if let Some(keys) = nlp_request.ssh_keys.clone().filter(|k| !k.is_empty()) {
            req.ssh_keys = Some(keys);
        }

        let intent = parsed["understood_intent"]
            .as_str()
            .unwrap_or("Create VM via LLM")
            .to_string();

        Ok(Some(NlpResponse {
            understood_intent: intent,
            parsed_request: req,
            confidence: 0.92,
            suggested_command: format!("rgn vms create --name {}", name),
            warnings: vec!["Parsed via OpenAI-compatible LLM".to_string()],
        }))
    }

    /// Generate example prompts for users
    pub fn get_example_prompts() -> Vec<String> {
        vec![
            "Create an Ubuntu 22.04 VM with 4 cores and 8GB RAM named web-server".to_string(),
            "Spin up a Windows Server VM with 8 cores and 16GB memory".to_string(),
            "Make me a small Ubuntu VM for testing with 2 cores".to_string(),
            "Create a powerful RHEL 9 VM with 16 cores and 32GB RAM for database".to_string(),
            "I need a Fedora VM with 4GB RAM called dev-machine".to_string(),
        ]
    }
}
