use crate::error::Result;
use crate::models::CreateVmRequest;
use serde::{Deserialize, Serialize};
use tracing::{debug, info};

/// Natural Language Processing for VM provisioning
/// Allows users to create VMs using plain English commands

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NlpRequest {
    pub prompt: String,
    pub context: Option<String>,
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
    // In production, this would connect to GPT-4, Claude, or local LLM
}

impl NlpProvisioner {
    pub fn new() -> Self {
        Self {}
    }

    /// Parse natural language request and convert to VM creation request
    pub async fn parse_request(&self, nlp_request: NlpRequest) -> Result<NlpResponse> {
        info!("AI parsing request: {}", nlp_request.prompt);

        let prompt = nlp_request.prompt.to_lowercase();

        // AI-powered intent recognition
        let intent = self.identify_intent(&prompt);
        let parsed_request = self.extract_vm_specs(&prompt)?;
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
        let intent = if prompt.contains("create") || prompt.contains("make") || prompt.contains("spin up") {
            "Create Virtual Machine".to_string()
        } else if prompt.contains("delete") || prompt.contains("remove") {
            "Delete Virtual Machine".to_string()
        } else if prompt.contains("scale") || prompt.contains("resize") {
            "Scale Virtual Machine".to_string()
        } else {
            "Create Virtual Machine (inferred)".to_string()
        };
        debug!("NLP intent identified: '{}' from prompt", intent);
        intent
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
        debug!("NLP extracted CPU: {} cores", cpu);

        // Memory extraction
        if let Some(mem) = self.extract_memory(prompt) {
            memory = mem;
        }
        debug!("NLP extracted memory: {}", memory);

        // Disk extraction
        if let Some(d) = self.extract_storage(prompt) {
            disk = d;
        }
        debug!("NLP extracted disk: {}", disk);

        // OS detection with NLP
        let image = self.detect_os(prompt);

        // Name extraction
        if let Some(n) = self.extract_name(prompt) {
            name = n;
        }
        debug!("NLP extracted name: {}", name);

        debug!("NLP extracted specs: name={name} cpu={cpu} memory={memory} disk={disk} image={image}");

        Ok(CreateVmRequest {
            name,
            namespace: None,
            cpu,
            memory,
            disk,
            image,
            network: None,
            auto_start: Some(auto_start),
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
                (regex::Regex::new(r"(\d+)\s*gb").unwrap(), "Gi"),
                (regex::Regex::new(r"(\d+)\s*gi").unwrap(), "Gi"),
                (regex::Regex::new(r"(\d+)gb").unwrap(), "Gi"),
            ]
        });

        for (re, suffix) in patterns {
            if let Some(caps) = re.captures(text) {
                if let Some(num) = caps.get(1) {
                    return Some(format!("{}{}", num.as_str(), suffix));
                }
            }
        }

        // Keyword-based extraction
        if text.contains("16") && (text.contains("gb") || text.contains("memory")) {
            return Some("16Gi".to_string());
        }
        if text.contains("8") && (text.contains("gb") || text.contains("memory")) {
            return Some("8Gi".to_string());
        }

        None
    }

    fn extract_storage(&self, text: &str) -> Option<String> {
        if text.contains("100") && text.contains("gb") {
            return Some("100Gi".to_string());
        }
        if text.contains("50") && text.contains("gb") {
            return Some("50Gi".to_string());
        }
        None
    }

    fn detect_os(&self, text: &str) -> String {
        // AI-powered OS detection
        let image = if text.contains("ubuntu") {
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
        };
        debug!("NLP OS detection: selected '{image}'");
        image
    }

    fn extract_name(&self, text: &str) -> Option<String> {
        // Look for "named" or "called" patterns
        if let Some(pos) = text.find("named") {
            return text[pos + 5..]
                .split_whitespace()
                .next()
                .map(|s| s.trim_matches(|c: char| !c.is_alphanumeric() && c != '-'))
                .map(String::from);
        }
        if let Some(pos) = text.find("called") {
            return text[pos + 6..]
                .split_whitespace()
                .next()
                .map(|s| s.trim_matches(|c: char| !c.is_alphanumeric() && c != '-'))
                .map(String::from);
        }
        None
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

        let confidence = (score / checks) * 100.0;
        debug!("NLP confidence: {confidence:.1}%");
        confidence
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

        debug!("NLP warnings: {} generated", warnings.len());

        warnings
    }

    fn generate_cli_equivalent(&self, prompt: &str) -> String {
        // Generate equivalent kubectl/virtctl command
        format!(
            "# AI interpreted your request:\n# '{}'\n# You could also use:\nvirtctl create vm ...",
            prompt
        )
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

impl Default for NlpProvisioner {
    fn default() -> Self {
        Self::new()
    }
}
